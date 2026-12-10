use clap::{FromArgMatches, Subcommand};
use eframe::egui;

use crate::{
    app_error::AppError,
    service::{Service, models::Request},
};

use super::{
    command::Command,
    models::{Response, User},
};

pub fn run(mut service: impl Service + 'static) -> Result<(), AppError> {
    // Build forms from the CLI definitions so both interfaces share arguments and validation.
    let parser = Command::augment_subcommands(clap::Command::new("vis"));
    // Turns clap names such as "add-game", "player_id", or "POINTS" into "Add game", "Player ID", or "Points".
    fn label(name: &str) -> String {
        let mut label = name
            .to_ascii_lowercase()
            .split(['-', '_'])
            .map(|word| if word == "id" { "ID" } else { word })
            .collect::<Vec<_>>()
            .join(" ");
        label[..1].make_ascii_uppercase();
        label
    }
    let all_actions: Vec<_> = parser
        .get_subcommands()
        .map(|command| (command.get_name().to_owned(), label(command.get_name())))
        .collect();
    // State of the signed-in screen; it exists only while a user is signed in.
    struct Workspace {
        user: User,
        actions: Vec<(String, String)>,
        selected: usize,
        values: Vec<String>,
        // Each repeatable option contains rows, and each row contains its named fields.
        repeated_values: Vec<Vec<Vec<String>>>,
        result_title: String,
        result: Result<String, AppError>,
    }
    let mut workspace: Option<Workspace> = None;
    let mut username = String::new();
    let mut password = String::new();
    let mut sign_in_error = String::new();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([850.0, 600.0])
            .with_min_inner_size([500.0, 400.0])
            // The window title identifies the app without a separate bundled icon.
            .with_icon(egui::IconData::default()),
        ..Default::default()
    };
    eframe::run_ui_native("Game library", options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(Workspace {
                user,
                actions,
                selected,
                values,
                repeated_values,
                result_title,
                result,
            }) = &mut workspace
            else {
                egui::Grid::new("sign-in")
                    .spacing([16.0, 8.0])
                    .show(ui, |ui| {
                        let label = ui.label("Username");
                        ui.add_sized([260.0, 24.0], egui::TextEdit::singleline(&mut username))
                            .labelled_by(label.id);
                        ui.end_row();
                        let label = ui.label("Password");
                        ui.add_sized(
                            [260.0, 24.0],
                            egui::TextEdit::singleline(&mut password).password(true),
                        )
                        .labelled_by(label.id);
                        ui.end_row();
                    });
                ui.add_space(8.0);
                let complete = !username.trim().is_empty() && !password.is_empty();
                if ui
                    .add_enabled(complete, egui::Button::new("Sign in"))
                    .clicked()
                {
                    match service.sign_in(username.trim(), &password) {
                        Ok(user) => {
                            let user = User::from(user);
                            let actions: Vec<_> = all_actions
                                .iter()
                                .filter(|(name, _)| user.actions.contains(&name.as_str()))
                                .cloned()
                                .collect();
                            // Action names are mapped by hand, so a typo would silently hide an action.
                            assert_eq!(
                                actions.len(),
                                user.actions.len(),
                                "every permitted action names a CLI subcommand"
                            );
                            let selected = actions
                                .iter()
                                .position(|(name, _)| name == "all-items")
                                .expect("every role can list all items");
                            password.clear();
                            sign_in_error.clear();
                            workspace = Some(Workspace {
                                result_title: actions[selected].1.clone(),
                                result: service
                                    .execute(Request::AllItems)
                                    .map(Response::from)
                                    .map(Response::text),
                                user,
                                actions,
                                selected,
                                values: Vec::new(),
                                repeated_values: Vec::new(),
                            });
                        }
                        Err(error) => sign_in_error = error.to_string(),
                    }
                }
                if !sign_in_error.is_empty() {
                    ui.colored_label(ui.visuals().error_fg_color, &sign_in_error);
                }
                return;
            };
            let mut signed_out = false;
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("Signed in as {} ({})", user.username, user.role));
                    if ui.button("Sign out").clicked() {
                        signed_out = true;
                    }
                });
                ui.add_space(8.0);
                let previous = *selected;
                egui::ComboBox::from_label("Action")
                    .selected_text(&actions[*selected].1)
                    .show_ui(ui, |ui| {
                        for (index, (_, label)) in actions.iter().enumerate() {
                            ui.selectable_value(selected, index, label);
                        }
                    });
                if *selected != previous {
                    values.clear();
                    repeated_values.clear();
                }
                let selected = *selected;
                let command = parser
                    .find_subcommand(&actions[selected].0)
                    .expect("the selected action comes from the command definitions");
                values.resize_with(command.get_positionals().count(), String::new);
                let repeated_arguments: Vec<_> = command
                    .get_arguments()
                    .filter(|argument| matches!(argument.get_action(), clap::ArgAction::Append))
                    .collect();
                if repeated_values.len() != repeated_arguments.len() {
                    *repeated_values = repeated_arguments
                        .iter()
                        .map(|argument| {
                            let names = argument
                                .get_value_names()
                                .expect("repeatable form arguments define their field labels");
                            vec![vec![String::new(); names.len()]]
                        })
                        .collect();
                }
                ui.add_space(8.0);
                egui::Grid::new(("fields", selected))
                    .spacing([16.0, 8.0])
                    .show(ui, |ui| {
                        for (index, argument) in command.get_positionals().enumerate() {
                            let mut label = label(argument.get_id().as_str());
                            if argument.get_id() == "release_date" {
                                label.push_str(" (YYYY-MM-DD)");
                            }
                            let label = ui.label(label);
                            // A grid otherwise shrinks empty text fields to its minimum column width.
                            ui.add_sized(
                                [260.0, 24.0],
                                egui::TextEdit::singleline(&mut values[index]),
                            )
                            .labelled_by(label.id);
                            ui.end_row();
                        }
                    });
                for (argument, entries) in repeated_arguments.iter().zip(repeated_values.iter_mut())
                {
                    ui.add_space(8.0);
                    ui.label(label(&argument.get_id().as_str().replace("_ids", "s")));
                    let names = argument
                        .get_value_names()
                        .expect("repeatable form arguments define their field labels");
                    let mut remove = None;
                    egui::ScrollArea::horizontal()
                        .id_salt(("repeated-scroll", selected, argument.get_id()))
                        .show(ui, |ui| {
                            egui::Grid::new(("repeated", selected, argument.get_id()))
                                .spacing([8.0, 8.0])
                                .show(ui, |ui| {
                                    let labels: Vec<_> = names
                                        .iter()
                                        .map(|name| ui.label(label(name.as_str())).id)
                                        .collect();
                                    ui.end_row();
                                    for (index, entry) in entries.iter_mut().enumerate() {
                                        for (value, label) in entry.iter_mut().zip(&labels) {
                                            ui.add_sized(
                                                [180.0, 24.0],
                                                egui::TextEdit::singleline(value),
                                            )
                                            .labelled_by(*label);
                                        }
                                        if ui.button("Remove").clicked() {
                                            remove = Some(index);
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                    if let Some(index) = remove {
                        entries.remove(index);
                    }
                    if ui
                        .button(format!(
                            "Add {}",
                            argument
                                .get_long()
                                .expect("repeatable form arguments have a long option")
                        ))
                        .clicked()
                    {
                        entries.push(vec![String::new(); names.len()]);
                    }
                }
                ui.add_space(8.0);
                let complete = values.iter().all(|value| !value.trim().is_empty())
                    && repeated_values.iter().all(|entries| {
                        !entries.is_empty()
                            && entries
                                .iter()
                                .flatten()
                                .all(|value| !value.trim().is_empty())
                    });
                if ui.add_enabled(complete, egui::Button::new("Run")).clicked() {
                    result_title.clone_from(&actions[selected].1);
                    // Rebuild the command line from the form so clap applies the CLI's parsing.
                    let mut arguments = vec!["vis".to_owned(), command.get_name().to_owned()];
                    for (argument, entries) in repeated_arguments.iter().zip(repeated_values.iter())
                    {
                        let option = format!(
                            "--{}",
                            argument
                                .get_long()
                                .expect("repeatable form arguments have a long option")
                        );
                        for entry in entries {
                            arguments.push(option.clone());
                            arguments.extend(entry.iter().cloned());
                        }
                    }
                    // End option parsing so values such as "--help" remain literal form input.
                    arguments.push("--".to_owned());
                    arguments.extend(values.iter().cloned());
                    *result = parser
                        .clone()
                        .try_get_matches_from(arguments)
                        .and_then(|matches| Command::from_arg_matches(&matches))
                        // Clap's later lines suggest terminal --help; the first names the bad field.
                        .map_err(|error| {
                            AppError(
                                error
                                    .to_string()
                                    .lines()
                                    .next()
                                    .expect("clap errors have a message")
                                    .to_owned(),
                            )
                        })
                        .and_then(Request::try_from)
                        .and_then(|request| service.execute(request))
                        .map(Response::from)
                        .map(Response::text);
                }
                ui.separator();
                ui.label(format!("Results: {result_title}"));
                match result {
                    Ok(text) => {
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            // A borrowed string keeps results selectable and copyable without allowing edits.
                            ui.add(
                                egui::TextEdit::multiline(&mut text.as_str())
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                    }
                    Err(error) => {
                        ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                    }
                }
            });
            if signed_out {
                service.sign_out();
                workspace = None;
                username.clear();
            }
        });
    })
    .map_err(|error| AppError(format!("Could not open the game library window: {error}")))
}
