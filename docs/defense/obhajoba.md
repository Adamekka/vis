---
title: Správce herní knihovny
subtitle: Dokumentace k projektu VIS
lang: cs
---

# Artefakt 1: Vize

Herní klub eviduje hry svých členů a jejich achievementy. Hra patří do více žánrů a má achievementy s body. Hráč má knihovnu her a odemyká achievementy her, které v knihovně má.

- **Administrátor** spravuje hráče, hry, žánry a achievementy.
- **Hráč** spravuje svou knihovnu a odemyká své achievementy.

Aplikace má příkazovou řádku i desktopové GUI. Data ukládá do PostgreSQL nebo do souboru JSON. Klub má asi 500 členů a 2 000 her.

# Artefakt 2: Funkční specifikace

![Diagram případů užití](diagrams/use-cases.svg)

## UC03 Zobrazení všech položek

**Popis:** Uživatel zobrazí hráče, hry, žánry, knihovny a achievementy.\
**Účastníci:** Hráč, Administrátor\
**Podmínky před spuštěním:** Uživatel je přihlášen.

**Hlavní průběh:**

1. Uživatel zvolí All items.
2. Uživatel klikne na Run.
3. Systém načte všechny položky.
4. Systém zjistí, že uživatel je administrátor.
5. Systém zobrazí výpis se všemi e-maily.

**Alternativní průběh (uživatel je hráč):**

4.1 Systém zjistí, že uživatel je hráč.\
4.2 Systém ponechá e-mail přihlášeného hráče.\
4.3 Systém nahradí ostatní e-maily textem `(hidden)`.\
4.4 Systém zobrazí výpis.\
4.5 Hráč ve výpisu najde ID her pro další akce.

**Stav po ukončení:** Data se nezmění.

![Diagram aktivit UC03](diagrams/activity-uc03.svg)

## UC09 Přidání hry do knihovny

**Popis:** Hráč přidá existující hru do své knihovny.\
**Účastníci:** Hráč\
**Podmínky před spuštěním:** Hráč je přihlášen a hra existuje.

**Hlavní průběh:**

1. Hráč zvolí Add to library.
2. Hráč zadá své ID a ID hry.
3. Hráč klikne na Run.
4. Systém ověří, že jde o knihovnu hráče.
5. Systém uloží hru do knihovny.
6. Systém zobrazí „Game added to library.“

**Alternativní průběh (hra už v knihovně je):**

5.1 Databáze odmítne duplicitní záznam.\
5.2 Systém zobrazí chybu.\
5.3 Hráč zvolí Library.\
5.4 Systém zobrazí knihovnu, ve které hra už je.\
5.5 Hráč případ užití ukončí.

**Stav po ukončení:** V tabulce `player_game` přibyl řádek.

![Diagram aktivit UC09](diagrams/activity-uc09.svg)

## UC10 Založení hry v knihovně hráče

**Popis:** Administrátor jedním krokem založí hru se žánry a achievementy a přidá ji hráči do knihovny.\
**Účastníci:** Administrátor\
**Podmínky před spuštěním:** Administrátor je přihlášen, hráč a žánry existují.

**Hlavní průběh:**

1. Administrátor zvolí Add game to library.
2. Administrátor vyplní ID hráče, název a datum vydání.
3. Administrátor přidá žánry a achievementy.
4. Administrátor klikne na Run.
5. Systém zvaliduje vstup.
6. Systém v jedné transakci uloží hru, žánry, achievementy a položku knihovny.
7. Systém zobrazí ID nové hry.

**Alternativní průběh (žánr neexistuje):**

6.1 Databáze odmítne neexistující žánr.\
6.2 Systém zruší transakci, nic se neuloží.\
6.3 Systém zobrazí chybu.\
6.4 Administrátor opraví ID žánru.\
6.5 Administrátor pokračuje krokem 4.

**Stav po ukončení:** Přibyly řádky v `game`, `game_genre`, `achievement` a `player_game`. Po chybě se nezmění nic.

![Diagram aktivit UC10](diagrams/activity-uc10.svg)

## UC11 Zobrazení knihovny

**Popis:** Hráč zobrazí své hry a jejich achievementy.\
**Účastníci:** Hráč\
**Podmínky před spuštěním:** Hráč je přihlášen.

**Hlavní průběh:**

1. Hráč zvolí Library.
2. Hráč zadá své ID.
3. Hráč klikne na Run.
4. Systém ověří, že ID patří hráči.
5. Systém načte hry a achievementy.
6. Systém zobrazí hry a u achievementů stav Locked nebo Unlocked.

**Alternativní průběh (cizí ID):**

4.1 Systém zjistí, že ID patří jinému hráči.\
4.2 Systém operaci odmítne.\
4.3 Systém zobrazí chybu oprávnění.\
4.4 Hráč opraví ID.\
4.5 Hráč pokračuje krokem 3.

**Stav po ukončení:** Data se nezmění.

![Diagram aktivit UC11](diagrams/activity-uc11.svg)

## UC12 Odemčení achievementu

**Popis:** Hráč odemkne achievement hry ze své knihovny.\
**Účastníci:** Hráč\
**Podmínky před spuštěním:** Hráč je přihlášen a achievement existuje.

**Hlavní průběh:**

1. Hráč zvolí Unlock.
2. Hráč zadá své ID a ID achievementu.
3. Hráč klikne na Run.
4. Systém ověří, že jde o hráčova odemčení.
5. Systém uloží odemčení.
6. Systém zobrazí „Achievement unlocked.“

**Alternativní průběh (hra není v knihovně):**

5.1 Databáze odemčení odmítne.\
5.2 Systém zobrazí chybu.\
5.3 Hráč přidá hru do knihovny (UC09).\
5.4 Systém hru uloží.\
5.5 Hráč pokračuje krokem 3.

**Stav po ukončení:** V tabulce `player_achievement` přibyl řádek.

![Diagram aktivit UC12](diagrams/activity-uc12.svg)

# Artefakt 3: Technická specifikace

![Konceptuální diagram tříd](diagrams/conceptual.svg)

**Odhad:** 500 hráčů, 2 000 her, 40 000 achievementů, 400 000 odemčení. To je desítky MB, takže stačí jeden databázový server.

**Rozhodnutí:**

- **Rust:** jeden spustitelný soubor bez běhového prostředí.
- **PostgreSQL:** vazby a unikátnost hlídají omezení v databázi.
- **JSON soubor:** provoz bez databázového serveru.
- **Vrstvy:** CLI i GUI sdílejí stejné operace.

# Artefakt 4: Návrh uživatelského rozhraní

GUI má výběr akce, pole formuláře, tlačítko Run a výsledek.

![Založení hry (UC10, kroky 1–4)](diagrams/ui-add-game.svg)

![Knihovna (UC11, kroky 1–6)](diagrams/ui-library.svg)

Stejné operace nabízí příkazová řádka:

```text
vis --user alex --password alex library 1
```

# Artefakt 5: Návrh domény

![Doménový model](diagrams/domain.svg)

![Datová vrstva](diagrams/data-access.svg)

![Sekvenční diagram UC10](diagrams/sequence-uc10.svg)

![Sekvenční diagram UC11](diagrams/sequence-uc11.svg)

**Vzory:**

- **Vrstvená architektura:** prezentace, služby, doména, data.
- **Service Layer:** `LibraryService` provádí všechny operace.
- **Data Mapper:** každá vrstva má své modely a mappery.
- **Transakce:** UC10 se uloží celé, nebo vůbec.

# Artefakt 6: Architektura

![Diagram komponent](diagrams/components.svg)

![Diagram nasazení](diagrams/deployment.svg)

# Artefakt 7: Implementace

Všech pět případů užití funguje v CLI i GUI nad PostgreSQL i JSON. Databáze se spustí příkazem `docker compose up -d --wait`.
