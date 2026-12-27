# DietRx

Know what a meal will do to *you*. Tell DietRx the conditions and diets you
manage, then type what you're eating, scan its barcode or photograph its
label: every condition gets a score from 1 (no concern) to 10 (very likely
to cause trouble), with the reasons, the triggers hiding on the label, and
what to swap. Log meals, how you feel, your medications and supplements,
blood pressure, ECG results and bowel movements, and DietRx points at the
likely culprits and finds your patterns.

An Android app: a Rust engine under a native
[Jetpack Compose](https://developer.android.com/compose) interface, built
and styled like [Evolve](https://github.com/singularity098/Evolve) (its
dark looks, Jost type and painted highlights, plus *Carrot*, the icon's
blues). Everything stays on the phone, and can be exported and imported whole.

<p align="center">
  <img src="docs/screenshots/today.jpg" alt="The Today tab: Check, Scan a barcode, How do you feel?, Medication and BP · ECG · gut, above today's meals, symptoms, medications and readings" width="300">
  &nbsp;
  <img src="docs/screenshots/journal.jpg" alt="The Journal tab: meals by day with their scores, filtered by Everything, Meals, Symptoms, Medications or Readings" width="300">
</p>

> DietRx gives information from published dietary guidance, not medical
> advice. Amounts are typical values and tolerance differs from person to
> person: check changes with your doctor or dietitian, and never rely on it
> for a severe allergy.

## Downloads

No GitHub account needed:

- [Latest release](https://github.com/singularity098/dietrx/releases/latest)
- [Development build](https://github.com/singularity098/dietrx/releases/tag/dev): the newest code, less tested

Once a day DietRx looks whether there's a newer build and shows a notice that opens its release
page; turn that off or pick development builds in Settings → Updates. It never downloads or installs
anything, and sends nothing about you.

## Conditions and diets

29, each scored by its own rules (`crates/dietrx/src/conditions.rs`), with a
strictness setting (Relaxed, Standard, Strict) for how little it takes:

* **Diets**: vegan, vegetarian, low carb / keto.
* **Allergies & intolerances**: dairy free, lactose intolerance, gluten free /
  coeliac, egg, soy, peanut & tree nut, fish & shellfish, nightshades.
* **Gut**: SIBO, hydrogen sulfide SIBO, low FODMAP / IBS, acid reflux,
  sucrose (table sugar, CSID), gallbladder / low fat.
* **Heart & circulation**: dysautonomia / POTS, heart arrhythmia, high blood
  pressure.
* **Headaches & histamine**: MSG, tyramine & histamine (headache triggers),
  histamine intolerance / MCAS.
* **Skin & sinuses**: cold sores (HSV-1: arginine beyond lysine),
  sinusitis & nasal polyps (alcohol, histamine, sulfites, salicylates).
* **Metabolism & hormones**: blood sugar (hyper and hypoglycemia), thyroid
  (hypothyroid / Hashimoto's), overactive thyroid, gout, low oxalate.

## How it scores

Every food in the knowledge base (`crates/dietrx/data/foods.txt`: some 1,200
foods, dishes and label ingredients, with over 6,300 names and spellings, Spanish
ones included) carries
its amounts of some 70 *triggers* per serving: nutrients in real units
(sugar, sucrose, sodium, caffeine, alcohol, fat, net carbs…) and the
compounds the conditions care about (gluten, lactose, milk protein,
fructans, GOS, excess fructose, polyols, sulfur, free glutamate, tyramine,
histamine and histamine liberators, nitrites, sulfites, purines, oxalate,
goitrogens, iodine, licorice, stimulants…). A meal adds them up, scaled to
the amounts eaten, and each condition turns the totals into points:

* **Dose matters.** Points grow with the amount and level off, so a pinch of
  garlic is a middling score for low FODMAP and three cloves a high one; one
  can of cola is a caution for blood sugar, three are an avoid. Glycemic
  load is softened by the meal's protein, fat and fibre.
* **Presence matters where it should.** Any gluten is a 10 for gluten free,
  any meat a 10 for vegetarian, however little was eaten.
* **Benefits count.** Coffee is a prokinetic (good for SIBO) and moderate
  coffee goes with *fewer* arrhythmias; salt helps POTS; omega-3 and
  potassium help the heart. When a food helps one of your conditions and
  hurts another (salt with POTS *and* high blood pressure), DietRx says so.
* **Context.** Notes where they matter: taper caffeine rather than stopping
  (withdrawal headaches, palpitations), grapefruit's drug interactions,
  levothyroxine and coffee or soy, leftovers building histamine…

### Gut motility

Every meal says what in it speeds the gut up or slows it down: coffee (decaf
too), sugar alcohols, excess fructose, lactose, fibre, chilli, alcohol and
ginger one way, fat (slower stomach emptying) the other, and foods with an
effect of their own (kiwi, prunes, flaxseed, psyllium, senna tea). The nearly 300
medications and supplements on the list carry theirs too: laxatives,
magnesium, metformin, prokinetics and some antibiotics speed it; opioids,
iron, calcium, GLP-1 medicines, anticholinergics, verapamil and loperamide
slow it (`crates/dietrx/src/motility.rs`, `meds.rs`).

### Medications

Pick from a pull-down list (brand names work too: Zoloft, Miralax, Ozempic)
or type anything, a one-off or a supplement that isn't listed; save the ones
you take every day as *your usual* to log them in one tap. Every meal is
checked against them: coffee with levothyroxine, grapefruit with simvastatin
or felodipine, tyramine with an MAOI, alcohol with metronidazole, potassium
with an ACE inhibitor, fat with a GLP-1 medicine… A medication known to bring
on a symptom (iron and constipation, metformin and diarrhoea) is counted
among that symptom's suspects, and Insights finds patterns with medications
as it does with foods. It's information from the drugs' labels, not advice:
never change a medication without asking.

### Hidden triggers

Labels hide triggers under other names, and DietRx knows them: yeast
extract, autolyzed yeast, hydrolysed vegetable protein, E620–E625 and
disodium inosinate/guanylate (MSG); malt, malt flavouring and malt vinegar
(gluten); casein, caseinate, whey and milk solids (dairy — including in
"non-dairy" creamer); inulin and chicory root (fructans); sorbitol, xylitol,
maltitol (polyols); celery powder in "uncured" meats (nitrites);
carmine, gelatin, shellac, lanolin vitamin D3 and isinglass (not vegan);
Worcestershire sauce, Caesar dressing, Thai curry paste and fish sauce
(fish and shellfish); and many more. Dishes carry theirs too: pho is
long-simmered broth, fish sauce and often MSG.

## Using it

Six tabs, and a swipe sideways moves between them:

* **Today**: check a food, scan a barcode, log how you feel, your
  medications, or a reading; today's meals, symptoms, medications, readings
  and totals (sugar, sodium, caffeine, fibre), and a warning when your
  caffeine drops sharply.
* **Readings** (on Today): blood pressure (with pulse, and lying, sitting or standing),
  an ECG's result (sinus rhythm, atrial fibrillation, extra beats, low or high
  heart rate…, from a watch, a KardiaMobile or a clinic) and bowel movements
  on the Bristol stool scale. Each says what it means (blood pressure by the
  ACC/AHA categories, with the AHA's advice for a very high one); a standing
  reading after a lying one shows the change (the heart-rate rise POTS is
  judged by, or a fall in blood pressure); and an out-of-the-ordinary one
  shows the meals and medications most likely behind it.
* **Check**: type a meal the way you'd say it ("2 slices whole wheat toast
  with butter and a large coffee"; amounts are optional), **scan a barcode**
  (read live from the camera as soon as it's in view, then looked up on
  [Open Food Facts](https://world.openfoodfacts.org); only the barcode is
  sent, and products are kept on the phone) or **photograph a label** (its
  ingredients and nutrition panel are read on the phone, and can be
  corrected). Packaged foods are estimated from the ingredient order
  and the nutrition panel, per serving. Dish names can be in Spanish too
  ("huevos con chorizo", "pollo con arroz y frijoles"). When only part of a
  meal is recognised, the score says so: it covers just what DietRx found.
  Then **Log it**.
* **Menu** (on Check): at a restaurant, **photograph each page of the
  menu** (or choose the photos). DietRx reads them on the phone, finds the
  dishes (name, description, price), and lists every one from least to most
  concern for your conditions, with what flags it. Tap a dish for its full
  analysis, or log it. A description describes its dish rather than adding
  to it ("chicken tikka masala: chicken in a creamy tomato sauce" is one
  curry), and a dish DietRx doesn't know is scored from its description.
  Dishes with words DietRx didn't recognise say so, and those it couldn't
  read at all come last: restaurants' recipes vary and menus leave things
  out, so it's a guide to what to ask about, never a guarantee.
* **Journal**: every meal, symptom, medication and reading, a day at a
  time, filtered to just one kind if you like. Each meal shows its worst
  score and what's behind it; tap it for the full analysis (edit, delete,
  log again). A symptom shows its likely
  triggers: the meals in the hours before it that carried the triggers known
  for that symptom (a migraine looks back 24 hours, reflux 4, a gout flare
  48), and caffeine withdrawal.
* **Insights**: patterns across your logs ("Headaches followed 4 of 5 meals
  with tyramine, compared with 1 of 12 other meals"; "Constipation followed
  4 of 5 days with iron"), recent symptoms with their likeliest trigger, your
  **gut motility** (how your bowel movements have been, what you've had that
  speeds or slows the gut, and what seems to move *you*: "Within 6 hours of
  coffee your stools averaged type 5.2, against 3.9 otherwise"), **heart and
  blood pressure** (your average, ECG results, standing up, and what seems to
  move them: "Your systolic averaged 136 within 3 hours of caffeine, against
  124 otherwise"), and a guide for each of your conditions: what to avoid,
  what to watch, what helps, and the label names to look out for.
* **Calendar**: the month, each day tinted by its worst meal, with a dot for
  its worst symptom; tap a day for its meals, symptoms, medications and
  readings.
* **Settings**: your conditions, your usual medications, barcode lookups, the look (theme and
  contrast), and your data: export everything to a folder (now, after
  every change, or once a day, even when DietRx isn't opened), choose how
  many automatic backups to keep (exports made by hand are never deleted),
  and import an export again, added to what's there or replacing it.

Text shared to DietRx from another app is checked as a meal; a photo shared
to it is read as a label.

## Building

The engine (`crates/dietrx`) holds the knowledge base, parses meals and
labels, scores them, links symptoms to meals, and keeps the data (one JSON
file, which is also the export format). UniFFI generates its Kotlin
bindings; the Compose app is in `android/`.

```bash
cargo test
cargo run -p dietrx --example explore -- "pho" "a small amount of garlic"
cargo run -p dietrx --example menu -- crates/dietrx/tests/menus/bistro.txt -c gluten_free,low_fodmap
```

```bash
ANDROID_HOME=~/Android/Sdk ANDROID_NDK_HOME=~/Android/Sdk/ndk/27.2.12479018 android/build-apk.sh release
```

It needs the SDK's platform and build-tools 35, the NDK, the Rust target
`aarch64-linux-android`, `cargo install cargo-ndk`, and Gradle 8. The APK
is `android/app/build/outputs/apk/release/DietRx-<version>-android-arm64.apk`.

Every push to GitHub builds the APK too: download it from the run's
*Artifacts* on the Actions tab (a `v*` tag also makes a release). CI signs
it with the release key from the repository secrets
(`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
`ANDROID_KEY_PASSWORD`), so each one installs over the last. A local build
without them (set `ANDROID_KEYSTORE_PATH` and the three passwords to use
the key) is signed with the debug key.

## Sources

Nutrients: USDA FoodData Central. FODMAPs: Monash University's research and
cut-offs. Histamine: the Swiss Interest Group Histamine Intolerance (SIGHI)
list. Tyramine: published food assays and MAOI diet limits. Purines and
oxalate: published tables (including Harvard's oxalate list). SIBO and
hydrogen sulfide SIBO: the Siebecker SIBO food guide and low-sulfur diets.
Medications: the drugs' prescribing information (US labels, UK SmPCs) for
common side effects and food interactions, gastroenterology guidelines
(AGA, ACG) and reviews of drugs and gut transit, and the NIH Office of
Dietary Supplements. Gut motility: Rao 1998 (coffee), Gonlachanvit 2003
(chilli), Wu 2008 (ginger), Chey 2021 (kiwi), Attaluri 2011 and Lever 2019
(prunes). Readings: the 2017 ACC/AHA blood pressure guideline, the Heart
Rhythm Society's 2015 POTS statement, the Bristol stool scale.
Products: Open Food Facts (Open Database Licence). On-device barcode and
text reading: Google ML Kit.

## Licence

[MIT](LICENSE). Jost is under the SIL Open Font Licence
(`assets/OFL-Jost.txt`).

<p align="center">
  <sub>DietRx is free software by</sub><br><br>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/lunar-magma/lunar-magma-dark.svg">
    <img src="docs/lunar-magma/lunar-magma-light.svg" alt="Lunar Magma" width="200">
  </picture>
</p>
