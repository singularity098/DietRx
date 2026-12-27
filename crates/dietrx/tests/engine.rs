//! The engine end to end: logging, persistence, suspects, patterns,
//! import and export.

use dietrx::*;

const H: i64 = 3_600_000;
const DAY: i64 = 24 * H;
const T0: i64 = 1_800_000_000_000;

fn engine() -> (std::sync::Arc<Engine>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::new(dir.path().to_string_lossy().into()).unwrap();
    (e, dir)
}

fn choose(e: &Engine, ids: &[&str]) {
    let mut s = e.settings();
    s.conditions = ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect();
    e.set_settings(s).unwrap();
}

fn meal(e: &Engine, at: i64, text: &str) -> String {
    e.log_meal(MealInput { eaten_at_ms: at, kind: MealKind::Lunch, name: String::new(), text: text.into(), label: None, notes: String::new() }).unwrap()
}

fn symptom(e: &Engine, at: i64, id: &str, severity: u8) -> String {
    e.log_symptom(SymptomInput { at_ms: at, symptom: id.into(), severity, notes: String::new() }).unwrap()
}

#[test]
fn meals_are_kept_and_scored() {
    let (e, dir) = engine();
    choose(&e, &["gluten_free", "low_fodmap"]);
    let id = meal(&e, T0, "whole wheat toast with butter");
    let list = e.meals_between(T0 - DAY, T0 + DAY);
    assert_eq!(list.len(), 1);
    assert!(list[0].overall >= 9);
    assert_eq!(list[0].flagged[0].id, "gluten_free");
    // It survives a restart.
    drop(e);
    let e = Engine::new(dir.path().to_string_lossy().into()).unwrap();
    assert_eq!(e.meal(id.clone()).unwrap().text, "whole wheat toast with butter");
    assert_eq!(e.settings().conditions.len(), 2);
    e.delete_meal(id).unwrap();
    assert!(e.meals_between(0, i64::MAX).is_empty());
}

#[test]
fn a_headache_points_at_the_pho() {
    let (e, _d) = engine();
    choose(&e, &["headache"]);
    meal(&e, T0, "oatmeal with blueberries");
    let pho = meal(&e, T0 + 4 * H, "pho");
    meal(&e, T0 + 8 * H, "an apple");
    let s = symptom(&e, T0 + 10 * H, "headache", 7);
    let sus = e.suspects(s);
    assert!(!sus.is_empty());
    assert_eq!(sus[0].meal_id, pho);
    assert!(sus[0].triggers.iter().any(|t| t.contains("glutamate") || t.contains("histamine")), "{:?}", sus[0].triggers);
}

#[test]
fn caffeine_withdrawal_is_a_suspect() {
    let (e, _d) = engine();
    for d in 1..9 {
        meal(&e, T0 - d * DAY, "2 cups of coffee");
    }
    let s = symptom(&e, T0 + 12 * H, "headache", 6);
    let sus = e.suspects(s);
    assert!(sus.iter().any(|s| s.meal_name == "Caffeine withdrawal"), "{sus:?}");
    assert!(e.caffeine_note(T0 + DAY).is_some());
}

#[test]
fn patterns_emerge() {
    let (e, _d) = engine();
    for d in 0..10 {
        let t = T0 + d * DAY;
        meal(&e, t, "oatmeal with strawberries");
        if d % 2 == 0 {
            meal(&e, t + 5 * H, "salami and aged cheddar with a glass of red wine");
            symptom(&e, t + 9 * H, "headache", 6);
        } else {
            meal(&e, t + 5 * H, "chicken with rice and green beans");
            symptom(&e, t + 9 * H, "headache", 0);
        }
    }
    let p = e.patterns();
    assert!(!p.is_empty());
    assert!(p.iter().any(|p| p.symptom == "headache" && (p.subject.contains("tyramine") || p.subject.contains("histamine") || p.subject == "red wine")), "{p:?}");
}

#[test]
fn export_and_import() {
    let (e, _d) = engine();
    choose(&e, &["sibo"]);
    meal(&e, T0, "pizza");
    symptom(&e, T0 + H, "bloating", 5);
    let json = e.export_json(T0).unwrap();
    let (f, _d2) = engine();
    let r = f.import_json(json.clone(), false).unwrap();
    assert_eq!((r.meals, r.symptoms), (1, 1));
    assert_eq!(f.settings().conditions.len(), 1);
    // Merging again adds nothing.
    let r = f.import_json(json, false).unwrap();
    assert_eq!((r.meals, r.symptoms), (0, 0));
    assert!(f.import_json("{\"app\":\"Other\"}".into(), true).is_err());
}

#[test]
fn guides_and_catalogs() {
    for c in condition_catalog() {
        let g = condition_guide(c.id.clone()).unwrap();
        assert!(!g.avoid.is_empty() || !g.caution.is_empty(), "{} has nothing to avoid", c.id);
    }
    let g = condition_guide("headache".into()).unwrap();
    assert!(g.hidden.iter().any(|h| h.name == "yeast extract"));
    let g = condition_guide("gluten_free".into()).unwrap();
    assert!(g.hidden.iter().any(|h| h.name == "malt"));
    assert!(symptom_catalog().len() > 10);
    assert_eq!(export_file_name("backup".into(), 1_764_340_000_000, 0), "dietrx-backup-2025-11-28-1426.json");
}

#[test]
fn recent_meals_count_repeats() {
    let (e, _d) = engine();
    meal(&e, T0, "coffee");
    meal(&e, T0 + DAY, "coffee");
    meal(&e, T0 + DAY + H, "bagel");
    let r = e.recent_meals(5);
    assert_eq!(r[0].text, "coffee");
    assert_eq!(r[0].times, 2);
}

fn med(e: &Engine, at: i64, name: &str) {
    e.log_meds(vec![MedInput { at_ms: at, name: name.into(), dose: String::new(), notes: String::new() }]).unwrap();
}

fn bowel(e: &Engine, at: i64, bristol: u8) -> String {
    e.log_reading(ReadingInput {
        at_ms: at,
        kind: ReadingKind::Bowel,
        systolic: None,
        diastolic: None,
        heart_rate: None,
        position: Position::Unknown,
        ecg: EcgResult::Unknown,
        bristol: Some(bristol),
        notes: String::new(),
    })
    .unwrap()
}

fn bp(e: &Engine, at: i64, sys: u32, dia: u32, hr: u32) -> String {
    e.log_reading(ReadingInput {
        at_ms: at,
        kind: ReadingKind::BloodPressure,
        systolic: Some(sys),
        diastolic: Some(dia),
        heart_rate: Some(hr),
        position: Position::Sitting,
        ecg: EcgResult::Unknown,
        bristol: None,
        notes: String::new(),
    })
    .unwrap()
}

#[test]
fn medications_check_meals_and_explain_constipation() {
    let (e, dir) = engine();
    let mut s = e.settings();
    s.my_meds = vec![MyMed { name: "Synthroid".into(), dose: "75 mcg".into() }];
    e.set_settings(s).unwrap();
    // A routine medication is checked against what's being eaten.
    let a = e.analyze_text("a large coffee".into());
    assert!(a.med_notes.iter().any(|n| n.starts_with("Synthroid:") && n.contains("coffee")), "{:?}", a.med_notes);
    // Something typed that isn't on the list is kept, with nothing assumed.
    med(&e, T0, "Grandma's tonic");
    assert!(!med_detail("Grandma's tonic".into()).known);
    let d = med_detail("ferrous sulfate".into());
    assert!(d.known && d.motility < 0.0 && d.foods.iter().any(|f| f.contains("Coffee")));
    // Iron the morning before hard stools is a suspect.
    med(&e, T0 + DAY, "Ferrous sulfate");
    let hard = bowel(&e, T0 + 2 * DAY, 1);
    let sus = e.reading_suspects(hard);
    assert!(sus.iter().any(|s| s.meal_name == "Ferrous sulfate" && !s.med_id.is_empty()), "{sus:?}");
    assert_eq!(e.meds_between(0, i64::MAX).len(), 2);
    assert_eq!(e.recent_med_names(5).len(), 2);
    // Kept, exported and imported.
    let json = e.export_json(T0).unwrap();
    drop(e);
    let e = Engine::new(dir.path().to_string_lossy().into()).unwrap();
    assert_eq!(e.counts().meds, 2);
    assert_eq!(e.counts().readings, 1);
    let (other, _d2) = engine();
    let r = other.import_json(json, false).unwrap();
    assert_eq!((r.meds, r.readings), (2, 1));
    assert_eq!(other.settings().my_meds.len(), 1);
}

#[test]
fn motility_patterns_from_bowel_movements() {
    let (e, _d) = engine();
    // Two weeks: coffee mornings bring looser stools; magnesium citrate days too.
    for day in 0..14 {
        let t = T0 + day * DAY;
        if day % 2 == 0 {
            meal(&e, t + 7 * H, "a large coffee");
            bowel(&e, t + 8 * H, 6);
        } else {
            meal(&e, t + 7 * H, "a cup of tea");
            bowel(&e, t + 8 * H, 3);
        }
        meal(&e, t + 12 * H, "rice and chicken");
    }
    let r = e.motility_report(T0 + 14 * DAY);
    assert!(!r.summary.is_empty());
    let coffee = r.effects.iter().find(|x| x.subject == "coffee").expect("a coffee effect");
    assert_eq!(coffee.direction, Motility::Speeds);
    assert_eq!(coffee.expected, Some(Motility::Speeds));
    assert!(r.known.iter().any(|k| k.name == "coffee"));
    // Loose stools are events that patterns can find.
    assert!(e.patterns().iter().any(|p| p.symptom == "stool_loose"), "{:?}", e.patterns());
}

#[test]
fn blood_pressure_and_caffeine() {
    let (e, _d) = engine();
    for day in 0..10 {
        let t = T0 + day * DAY;
        if day % 2 == 0 {
            meal(&e, t + 8 * H, "2 cups of coffee");
            bp(&e, t + 9 * H, 138, 86, 84);
        } else {
            meal(&e, t + 8 * H, "oatmeal");
            bp(&e, t + 9 * H, 122, 78, 70);
        }
    }
    let v = e.vitals_summary(T0 + 10 * DAY);
    assert!(v.bp.contains("130/82"), "{}", v.bp);
    assert_eq!(v.bp_category, "Stage 1 high");
    assert!(v.effects.iter().any(|x| x.contains("systolic") && x.contains("caffeine")), "{:?}", v.effects);
    let high = e.readings_between(T0, T0 + DAY)[0].clone();
    assert_eq!(high.category, "Stage 1 high");
    let sus = e.reading_suspects(high.reading.id);
    assert!(sus.iter().any(|s| s.triggers.iter().any(|t| t.contains("caffeine"))), "{sus:?}");
}

#[test]
fn a_day_with_nothing_logged_is_no_caffeine_drop() {
    let (e, _d) = engine();
    for d in 1..9 {
        meal(&e, T0 - d * DAY, "2 cups of coffee");
    }
    // DietRx wasn't opened at all the day after.
    assert_eq!(e.caffeine_note(T0 + DAY), None);
    meal(&e, T0 + H, "2 eggs");
    assert!(e.caffeine_note(T0 + DAY).unwrap().contains("0 mg yesterday"));
}

#[test]
fn too_much_caffeine_is_noted_for_anyone() {
    let (e, _d) = engine();
    meal(&e, T0 + H, "5 cups of coffee");
    assert!(e.caffeine_note(T0).unwrap().contains("400 mg"));
}

#[test]
fn a_usual_day_is_the_average_of_the_days_logged() {
    let (e, _d) = engine();
    for d in [1, 3, 5, 7] {
        meal(&e, T0 - d * DAY, "2 cups of coffee");
    }
    meal(&e, T0 + H, "2 eggs");
    assert!(e.caffeine_note(T0 + DAY).unwrap().contains("190 mg a day"), "{:?}", e.caffeine_note(T0 + DAY));
}

#[test]
fn medication_patterns_need_no_meals_and_ignore_case() {
    let (e, _d) = engine();
    for d in 0..12 {
        if d % 3 == 0 {
            med(&e, T0 + d * DAY, if d % 2 == 0 { "Ibuprofen" } else { "ibuprofen " });
            symptom(&e, T0 + d * DAY + 2 * H, "reflux", 6);
        } else {
            symptom(&e, T0 + d * DAY + 2 * H, "reflux", 0);
        }
    }
    let p = e.patterns();
    let p: Vec<_> = p.iter().filter(|p| p.subject.eq_ignore_ascii_case("ibuprofen")).collect();
    assert_eq!(p.len(), 1, "{p:?}");
    assert_eq!(p[0].with_total, 4);
}

#[test]
fn patterns_compare_with_something() {
    let (e, _d) = engine();
    for d in 0..6 {
        meal(&e, T0 + d * DAY, "pho");
        symptom(&e, T0 + d * DAY + 3 * H, "headache", 7);
    }
    // Pho every time: nothing to compare it with.
    assert!(e.patterns().iter().all(|p| p.without_total >= 2), "{:?}", e.patterns());
}

#[test]
fn unreadable_data_is_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_string_lossy().to_string();
    std::fs::write(dir.path().join("data.json"), "{ not json").unwrap();
    assert!(matches!(Engine::new(path.clone()), Err(DietError::BadData { .. })));
    // Opening again starts afresh, and the old file is still there.
    let e = Engine::new(path).unwrap();
    assert_eq!(e.counts().meals, 0);
    let kept: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("data-unreadable-")).collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(std::fs::read_to_string(kept[0].path()).unwrap(), "{ not json");
}

#[test]
fn data_that_cant_be_opened_isnt_an_empty_diary() {
    let dir = tempfile::tempdir().unwrap();
    // A folder in the file's place: there, but not readable as a file.
    std::fs::create_dir(dir.path().join("data.json")).unwrap();
    assert!(matches!(Engine::new(dir.path().to_string_lossy().to_string()), Err(DietError::Io { .. })));
}

#[test]
fn a_change_that_cant_be_saved_didnt_happen() {
    let (e, d) = engine();
    meal(&e, T0, "2 eggs");
    // A folder where the temporary file goes: saving fails.
    let tmp = d.path().join("data.tmp");
    std::fs::create_dir(&tmp).unwrap();
    let input = MealInput { eaten_at_ms: T0 + H, kind: MealKind::Snack, name: String::new(), text: "toast".into(), label: None, notes: String::new() };
    assert!(e.log_meal(input.clone()).is_err());
    assert_eq!(e.counts().meals, 1);
    std::fs::remove_dir(&tmp).unwrap();
    e.log_meal(input).unwrap();
    assert_eq!(e.counts().meals, 2);
}

#[test]
fn imports_are_checked_and_sorted() {
    let (e, _d) = engine();
    let err = e.import_json(r#"{"hello": 1}"#.into(), false).unwrap_err();
    assert!(err.to_string().contains("isn't a DietRx export"), "{err}");
    meal(&e, T0, "2 eggs");
    meal(&e, T0 + H, "toast");
    let mut v: serde_json::Value = serde_json::from_str(&e.export_json(T0).unwrap()).unwrap();
    v["meals"].as_array_mut().unwrap().reverse();
    e.import_json(v.to_string(), true).unwrap();
    let times: Vec<i64> = e.meals_between(0, T0 + DAY).iter().map(|m| m.eaten_at_ms).collect();
    assert_eq!(times, [T0, T0 + H]);
}

#[test]
fn a_meal_nothing_is_known_about_keeps_its_name() {
    let (e, _d) = engine();
    meal(&e, T0, "zorblax");
    assert_eq!(e.recent_meals(5)[0].name, "zorblax");
}
