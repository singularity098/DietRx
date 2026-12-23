# CLAUDE.md

Notes for Claude working on DietRx.

## Git workflow

- **Commit and push directly to `main`.** Don't create feature branches or open pull requests unless the owner asks for one.
- Claude Code setups (the web version especially) may create their own working branch for the session. Even then, don't use that branch: commit on `main` and push `main`
  (`git push origin HEAD:main`). Don't push the session branch.
- This is a solo project: branches and PRs add very little here and create unwanted overhead.

## The project

See `README.md`. A Rust engine (`crates/dietrx`, exposed through UniFFI) under a Jetpack
Compose app (`android/`), built and styled like Evolve (singularity098/Evolve): its dark looks,
Jost type, painted highlights, panels and icon style. `cargo test` tests the engine;
`android/build-apk.sh` builds the APK, named `DietRx-<version>-android-arm64.apk` (`<App>-<version>-<platform>-<architecture>`).

- The food knowledge base is `crates/dietrx/data/foods.txt` (format at its top); the
  conditions' rules are in `crates/dietrx/src/conditions.rs`; symptoms and their windows in
  `symptoms.rs`; medications and supplements (their classes, gut motility,
  side effects and food interactions) in `meds.rs`; what moves the gut in
  `motility.rs`; blood pressure, ECG and bowel readings in `readings.rs`.
  Every amount there should come from published data (USDA, Monash FODMAP,
  SIGHI, tyramine/purine/oxalate tables) — say where in a comment when it isn't obvious.
- After changing foods or rules, run `cargo test` and look at real meals with
  `cargo run -p dietrx --example explore -- "pho" "2 slices whole wheat toast"`.
- Menus (`menu.rs`): sample pages are in `crates/dietrx/tests/menus/`; see how one is
  read and ranked with `cargo run -p dietrx --example menu -- <page.txt>... -c <condition ids>`.
- The database is JSON and doubles as the export format: only ever add fields (with serde
  defaults), never rename them.
- The APK is signed with the release key from the repository secrets
  (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
  `ANDROID_KEY_PASSWORD`), decoded by the workflow; never commit a keystore.

## Wording

DietRx gives information, not medical advice: keep that clear wherever it makes a claim, and
don't promise diagnoses. Scores are 1 (no concern) to 10 (very likely to cause trouble).

## Versions, builds and updates

(owner, 2026-12-23) The version is in `Cargo.toml`, the build is the `android.yml` run number (never
rename the file: that restarts the count; it is the `versionCode` too), the channel release, dev or
local (`APP_BUILD` / `APP_CHANNEL`). CI publishes a passing main to the rolling `dev` pre-release and
a `v<version>` tag as a release (`.github/scripts/publish-release.sh`). `ui/Updates.kt` has the daily
update check (off by default in local builds): it only notifies and links, never downloads or
installs. Keep Actions artifact names (Yoink follows them). Never create a version tag or release
without asking.

## Lunar Magma, About and the licence

- Lunar Magma is the name the owner publishes this software under (owner, 2026-12-21). Settings → About DietRx shows its logo, drawn as paths in the theme's colours (`ui/LunarMagma.kt`); the README uses `docs/lunar-magma/`. Everything about the app (version, credits, paths, disclaimers) is in the dialog: Settings has only the button, no About section around it (owner, 2026-12-21).
- DietRx is MIT.
