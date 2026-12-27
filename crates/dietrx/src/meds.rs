//! Medications and supplements: the list to pick from, what each does to
//! the gut's movement, and the foods that matter with it.
//!
//! A medicine belongs to a class (metformin to "metformin", sertraline to
//! the SSRIs), and the class carries what's known: its effect on motility
//! (+ speeds, − slows, about −3 to +3), the symptoms it commonly brings on,
//! and food interactions (a trigger, the amount in a meal that's worth a
//! note, and the note). Anything typed that isn't on the list is kept as
//! typed, with nothing assumed about it.
//!
//! Sources: the drugs' prescribing information (US labels and the UK's
//! SmPCs, for common side effects and food interactions), the American
//! Gastroenterological Association and ACG guidelines on constipation and
//! IBS (laxatives, secretagogues, antispasmodics, tricyclics), Camilleri et
//! al. on drugs and gut transit (opioids, anticholinergics, GLP-1 agonists,
//! calcium-channel blockers), Bailey et al., CMAJ 2013 (grapefruit), the
//! MAOI tyramine diet (under 6 mg a meal), and the Office of Dietary
//! Supplements fact sheets (magnesium, iron, calcium, vitamin C).
//!
//! DietRx gives information, not medical advice: the notes say what's
//! known, and send people to their doctor or pharmacist for what to do.

use crate::triggers::T;

pub struct Class {
    pub id: &'static str,
    /// "SSRI antidepressant".
    pub label: &'static str,
    pub group: &'static str,
    pub supplement: bool,
    /// + speeds the gut, − slows it (about −3 to +3).
    pub motility: f64,
    pub motility_why: &'static str,
    /// Symptom ids (`symptoms.rs`) it commonly brings on, besides what its
    /// motility explains.
    pub effects: &'static [&'static str],
    /// (trigger, amount in a meal worth a note, the note)
    pub foods: &'static [(T, f64, &'static str)],
    pub about: &'static str,
}

pub struct Drug {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub class: &'static str,
    /// Its own motility, when it differs from its class's.
    pub motility: Option<f64>,
}

pub const GROUPS: [&str; 9] = [
    "Gut",
    "Heart & blood pressure",
    "Pain",
    "Mental health & sleep",
    "Diabetes & weight",
    "Thyroid & hormones",
    "Allergy & histamine",
    "Antibiotics",
    "Supplements",
];

use T::*;

const GRAPEFRUIT_NOTE: &str = "Grapefruit (and Seville orange, pomelo) blocks the enzyme that breaks this medicine down, raising its level: ask your pharmacist whether to avoid it.";
const ALCOHOL_SEDATION: &str = "Alcohol adds to this medicine's drowsiness and slows reactions.";
const POTASSIUM_KEEP: &str = "This medicine keeps potassium in the body: a lot of high-potassium food or a potassium salt substitute can push it too high. Most people needn't limit potassium foods unless their doctor says so.";
const LICORICE_K: &str = "Real licorice lowers potassium and raises blood pressure, working against this medicine.";

macro_rules! class {
    ($id:literal, $label:literal, $group:literal, $supp:literal, $mot:expr, $why:literal, [$($e:literal),*], [$(($t:expr, $amt:expr, $note:expr)),*], $about:literal) => {
        Class { id: $id, label: $label, group: $group, supplement: $supp, motility: $mot, motility_why: $why, effects: &[$($e),*], foods: &[$(($t, $amt, $note)),*], about: $about }
    };
}

pub const CLASSES: &[Class] = &[
    // ---------------------------------------------------------------- gut
    class!("ppi", "Proton pump inhibitor (acid reducer)", "Gut", false, 0.0, "", [], [],
        "Cuts stomach acid. Long-term use is linked to SIBO, and to lower B12 and magnesium; take it 30–60 minutes before a meal."),
    class!("h2", "H2 blocker (acid reducer)", "Gut", false, 0.0, "", [], [], "Cuts stomach acid; famotidine is also used for histamine symptoms (MCAS)."),
    class!("prokinetic", "Prokinetic", "Gut", false, 2.0, "Speeds stomach emptying and moves food through the gut (used for gastroparesis, and after SIBO treatment).", ["diarrhea", "abdominal_pain"], [], ""),
    class!("osmotic_lax", "Osmotic laxative", "Gut", false, 2.0, "Draws water into the bowel to soften stool and speed it along (within hours to a day or two).", ["bloating", "gas"], [], ""),
    class!("lactulose", "Osmotic laxative (lactulose)", "Gut", false, 2.0, "Draws water into the bowel; it's a sugar the gut bacteria ferment, so gas and bloating are common.", ["bloating", "gas", "abdominal_pain"], [], "Lactulose is a FODMAP: unhelpful with SIBO or IBS."),
    class!("stimulant_lax", "Stimulant laxative", "Gut", false, 2.5, "Makes the bowel contract: it works in 6–12 hours (minutes as a suppository).", ["abdominal_pain", "diarrhea"], [], "Fine now and then; ask a doctor before using it every day."),
    class!("softener", "Stool softener", "Gut", false, 0.5, "Lets water into stool to soften it (a weak effect on its own).", [], [], ""),
    class!("secretagogue", "Secretagogue (IBS-C and constipation)", "Gut", false, 2.0, "Draws fluid into the bowel; diarrhoea is the commonest side effect.", ["diarrhea", "bloating"], [], ""),
    class!("antidiarrheal", "Antidiarrhoeal", "Gut", false, -2.5, "Slows the bowel (loperamide is an opioid that stays in the gut).", ["constipation", "bloating"], [], ""),
    class!("bismuth", "Bismuth (Pepto-Bismol)", "Gut", false, -1.0, "Firms loose stools (and turns them black, harmlessly).", [], [(Salicylate, 0.0, "Bismuth subsalicylate is a salicylate: count it alongside the salicylates in food if they trouble you.")],
        "Pepto-Bismol is bismuth subsalicylate, a relative of aspirin."),
    class!("antispasmodic", "Antispasmodic (anticholinergic)", "Gut", false, -1.5, "Relaxes the gut's muscle: eases cramps but slows the bowel and can constipate.", ["constipation", "dizziness"], [], ""),
    class!("ondansetron", "Anti-nausea (5-HT3 blocker)", "Gut", false, -1.5, "Slows the bowel: constipation is common.", ["constipation", "headache"], [], ""),
    class!("ibsd", "IBS-D medicine", "Gut", false, -2.0, "Slows the bowel (for IBS with diarrhoea).", ["constipation"], [(Alcohol, 28.0, "With eluxadoline, more than 3 drinks a day raises the risk of pancreatitis.")], ""),
    class!("antacid_ca", "Antacid (calcium)", "Gut", false, -1.0, "Calcium can constipate.", ["constipation"], [], "Calcium binds some medicines (levothyroxine, iron, tetracyclines, quinolones): keep them apart."),
    class!("antacid_al", "Antacid (aluminium)", "Gut", false, -1.0, "Aluminium can constipate.", ["constipation"], [], ""),
    class!("antacid_mg", "Antacid (magnesium)", "Gut", false, 2.0, "Magnesium draws water into the bowel: a laxative.", ["diarrhea"], [], ""),
    class!("bile_binder", "Bile acid binder", "Gut", false, -1.5, "Binds bile acids: firms loose stools, often constipates.", ["constipation", "bloating"], [], "Binds other medicines too: take them 1 hour before or 4 hours after."),
    class!("rifaximin", "Gut antibiotic (rifaximin)", "Gut", false, 0.0, "", [], [], "Stays in the gut; used for SIBO and IBS with diarrhoea."),
    class!("gut_other", "Gut medicine", "Gut", false, 0.0, "", [], [], ""),
    class!("enzyme", "Digestive enzyme", "Gut", true, 0.0, "", [], [], "Lactase helps with lactose, alpha-galactosidase (Beano) with beans' GOS, pancreatic enzymes with fat."),
    // ---------------------------------------------------------------- heart
    class!("beta_blocker", "Beta blocker", "Heart & blood pressure", false, 0.0, "", ["fatigue", "dizziness"], [(Alcohol, 14.0, "Alcohol adds to this medicine's lowering of blood pressure: dizziness on standing.")],
        "Slows the heart; can hide the racing heart that warns of low blood sugar."),
    class!("ccb_rate", "Calcium channel blocker (verapamil, diltiazem)", "Heart & blood pressure", false, -1.5, "Relaxes the gut's muscle too: constipation is common (verapamil especially).", ["constipation", "dizziness"], [(Grapefruit, 0.3, GRAPEFRUIT_NOTE)], ""),
    class!("ccb_dhp", "Calcium channel blocker", "Heart & blood pressure", false, -0.5, "Can constipate a little.", ["flushing", "headache", "dizziness"], [(Grapefruit, 0.3, GRAPEFRUIT_NOTE)],
        "Grapefruit matters most with felodipine and nifedipine, much less with amlodipine."),
    class!("ace", "ACE inhibitor", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [(Potassium, 1200.0, POTASSIUM_KEEP)], "A dry cough is a common side effect."),
    class!("arb", "ARB (angiotensin receptor blocker)", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [(Potassium, 1200.0, POTASSIUM_KEEP)], ""),
    class!("k_sparing", "Potassium-sparing diuretic", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [(Potassium, 1000.0, POTASSIUM_KEEP), (Licorice, 0.3, LICORICE_K)], ""),
    class!("thiazide", "Thiazide diuretic", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [(Licorice, 0.3, LICORICE_K), (Alcohol, 28.0, "Alcohol adds to this medicine's lowering of blood pressure: dizziness on standing.")],
        "Can lower potassium and sodium, and raise uric acid (gout)."),
    class!("loop", "Loop diuretic", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [(Licorice, 0.3, LICORICE_K)], "Lowers potassium."),
    class!("statin_cyp", "Statin", "Heart & blood pressure", false, 0.0, "", [], [(Grapefruit, 0.3, "Grapefruit raises the level of simvastatin and lovastatin many times over (atorvastatin less), with a risk of muscle damage: ask your pharmacist whether to avoid it.")], ""),
    class!("statin", "Statin", "Heart & blood pressure", false, 0.0, "", [], [], "Not affected by grapefruit."),
    class!("warfarin", "Warfarin", "Heart & blood pressure", false, 0.0, "", [], [(Alcohol, 28.0, "Heavy drinking changes how warfarin works: keep alcohol light and steady."), (Grapefruit, 0.3, "Grapefruit and cranberry juice can strengthen warfarin: ask your anticoagulation clinic.")],
        "Keep vitamin K (leafy greens) about the same from week to week rather than avoiding it."),
    class!("doac", "Anticoagulant (DOAC)", "Heart & blood pressure", false, 0.0, "", [], [(Grapefruit, 0.3, GRAPEFRUIT_NOTE)], ""),
    // Indigestion and stomach pain in 35% of people in the trials (the Pradaxa label); grapefruit isn't an issue.
    class!("dabigatran", "Anticoagulant (dabigatran)", "Heart & blood pressure", false, 0.0, "", ["reflux", "abdominal_pain"], [], "Indigestion is common: take it with a full glass of water, and with food if it upsets your stomach."),
    class!("antiplatelet", "Antiplatelet", "Heart & blood pressure", false, 0.0, "", [], [(Alcohol, 28.0, "Heavy drinking with an antiplatelet medicine raises the risk of stomach bleeding.")], "Keeps platelets from clumping together."),
    class!("ezetimibe", "Cholesterol absorption inhibitor", "Heart & blood pressure", false, 0.0, "", ["diarrhea", "joint_pain"], [], "Lowers how much cholesterol the gut takes in; not a statin, and not affected by grapefruit."),
    class!("digoxin", "Digoxin", "Heart & blood pressure", false, 0.0, "", ["nausea"], [(Licorice, 0.3, "Licorice lowers potassium, which makes digoxin more toxic."), (Fiber, 10.0, "A lot of fibre at once (bran, psyllium) can cut digoxin's absorption: keep them a couple of hours apart.")], ""),
    class!("amiodarone", "Antiarrhythmic", "Heart & blood pressure", false, -0.5, "Can constipate.", ["nausea"], [(Grapefruit, 0.3, GRAPEFRUIT_NOTE)], ""),
    // Diarrhoea in 9% of people, against 6% on a placebo; grapefruit juice is to be avoided (the Multaq label).
    class!("dronedarone", "Antiarrhythmic", "Heart & blood pressure", false, 0.5, "Can loosen stools.", ["nausea", "fatigue"], [(Grapefruit, 0.3, GRAPEFRUIT_NOTE)], ""),
    class!("antiarrhythmic", "Antiarrhythmic", "Heart & blood pressure", false, 0.0, "", ["dizziness"], [], ""),
    class!("midodrine", "Midodrine", "Heart & blood pressure", false, 0.0, "", [], [], "Raises blood pressure for POTS and orthostatic hypotension; don't take it within 4 hours of lying down."),
    class!("fludrocortisone", "Fludrocortisone", "Heart & blood pressure", false, 0.0, "", [], [(Licorice, 0.3, "Licorice works like fludrocortisone: together they can push blood pressure up and potassium down.")],
        "Holds on to salt and water (for POTS); it can lower potassium."),
    class!("ivabradine", "Ivabradine", "Heart & blood pressure", false, 0.0, "", [], [(Grapefruit, 0.3, "Grapefruit juice doubles ivabradine's level: avoid it (the label says so).")], "Slows the heart rate (used for POTS off-label)."),
    class!("pyridostigmine", "Pyridostigmine", "Heart & blood pressure", false, 1.5, "Speeds the gut: cramps and loose stools are common (it's even used for constipation).", ["abdominal_pain", "diarrhea"], [], "Used for POTS and myasthenia."),
    class!("clonidine", "Clonidine", "Heart & blood pressure", false, -1.0, "Can constipate.", ["fatigue", "dizziness"], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    class!("nitrate", "Nitrate", "Heart & blood pressure", false, 0.0, "", ["headache", "dizziness"], [(Alcohol, 14.0, "Alcohol adds to nitrates' lowering of blood pressure: dizziness and fainting.")], ""),
    // ---------------------------------------------------------------- pain
    class!("opioid", "Opioid", "Pain", false, -3.0, "Opioids slow the whole gut: constipation in most people who take them regularly.", ["constipation", "nausea", "fatigue"], [(Alcohol, 7.0, "Never with alcohol: together they can slow breathing dangerously.")], ""),
    class!("nsaid", "NSAID (anti-inflammatory)", "Pain", false, 0.0, "", ["reflux", "abdominal_pain"], [(Alcohol, 14.0, "Alcohol with an NSAID raises the risk of stomach bleeding.")], "Take with food; can raise blood pressure."),
    class!("aspirin", "Aspirin", "Pain", false, 0.0, "", ["reflux"], [(Alcohol, 14.0, "Alcohol with aspirin raises the risk of stomach bleeding.")], "Aspirin is the strongest salicylate of all: if salicylates trouble you, it counts most."),
    class!("acetaminophen", "Acetaminophen (paracetamol)", "Pain", false, 0.0, "", [], [(Alcohol, 42.0, "Three or more drinks a day with acetaminophen risks liver damage.")], ""),
    class!("triptan", "Triptan (migraine)", "Pain", false, 0.0, "", ["dizziness", "fatigue"], [], ""),
    class!("gabapentinoid", "Gabapentin / pregabalin", "Pain", false, 0.0, "", ["dizziness", "fatigue", "brain_fog"], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    class!("muscle_relaxant", "Muscle relaxant", "Pain", false, -0.5, "Can constipate (cyclobenzaprine is anticholinergic).", ["fatigue", "dizziness"], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    // ---------------------------------------------------------------- mental health
    class!("ssri", "SSRI antidepressant", "Mental health & sleep", false, 0.5, "Serotonin moves the gut: SSRIs often loosen stools at first (sertraline most; paroxetine tends to constipate).", ["nausea", "insomnia"], [(Alcohol, 14.0, "Alcohol can worsen low mood and adds to drowsiness.")], ""),
    class!("snri", "SNRI antidepressant", "Mental health & sleep", false, 0.0, "", ["nausea", "insomnia"], [(Alcohol, 28.0, "Heavy drinking with duloxetine strains the liver.")], ""),
    class!("tca", "Tricyclic antidepressant", "Mental health & sleep", false, -1.5, "Anticholinergic: slows the gut and constipates (low doses are used for IBS with diarrhoea for just this).", ["constipation", "fatigue", "dizziness"], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    class!("maoi", "MAOI", "Mental health & sleep", false, 0.0, "", ["dizziness", "insomnia"], [(Tyramine, 3.0, "With an MAOI, tyramine can send blood pressure dangerously high: MAOI diets keep it under about 6 mg a meal (aged cheese, cured meats, soy sauce, tap beer, sauerkraut).")],
        "Selegiline patches at low doses and rasagiline need fewer food limits: ask your prescriber."),
    class!("bupropion", "Bupropion", "Mental health & sleep", false, 0.0, "", ["insomnia", "anxiety"], [(Alcohol, 28.0, "Heavy drinking (or stopping suddenly) with bupropion raises the risk of a seizure.")], ""),
    class!("lithium", "Lithium", "Mental health & sleep", false, 0.0, "", ["nausea", "diarrhea"], [(Sodium, 2000.0, "A big change in salt changes your lithium level: keep salt and fluids about the same every day."), (Caffeine, 300.0, "Large or changing amounts of caffeine shift lithium levels: keep it steady.")], ""),
    class!("antipsychotic", "Antipsychotic", "Mental health & sleep", false, -0.5, "Can constipate.", ["fatigue", "dizziness"], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    class!("clozapine", "Clozapine", "Mental health & sleep", false, -3.0, "Slows the gut a lot: constipation is common and can be serious: tell your team if you go 2–3 days without a bowel movement.", ["constipation", "fatigue"], [(Caffeine, 200.0, "Caffeine raises clozapine levels: keep it steady from day to day.")], ""),
    class!("benzo", "Benzodiazepine", "Mental health & sleep", false, 0.0, "", ["fatigue", "brain_fog"], [(Alcohol, 7.0, "Never with alcohol: together they can slow breathing dangerously.")], ""),
    class!("sleep_drug", "Sleep medicine", "Mental health & sleep", false, 0.0, "", ["fatigue", "brain_fog"], [(Alcohol, 7.0, ALCOHOL_SEDATION)], ""),
    class!("amphetamine", "Stimulant (amphetamine)", "Mental health & sleep", false, 0.0, "", ["insomnia", "anxiety", "palpitations"], [(Caffeine, 100.0, "Caffeine adds to the stimulant: jitters, a racing heart, poor sleep."), (Acidic, 1.0, "Acidic drinks and vitamin C around a dose can cut how much amphetamine is absorbed.")], ""),
    class!("methylphenidate", "Stimulant (methylphenidate)", "Mental health & sleep", false, 0.0, "", ["insomnia", "anxiety", "palpitations"], [(Caffeine, 100.0, "Caffeine adds to the stimulant: jitters, a racing heart, poor sleep.")], ""),
    class!("buspirone", "Buspirone", "Mental health & sleep", false, 0.0, "", ["dizziness"], [(Grapefruit, 0.3, "Grapefruit raises buspirone's level several times over: avoid large amounts.")], ""),
    class!("mental_other", "Mental health medicine", "Mental health & sleep", false, 0.0, "", [], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    // ---------------------------------------------------------------- diabetes
    class!("metformin", "Metformin", "Diabetes & weight", false, 1.5, "Diarrhoea is common, especially at first (the extended-release form is gentler).", ["bloating", "gas", "nausea", "abdominal_pain"], [(Alcohol, 42.0, "Heavy drinking with metformin risks lactic acidosis and low blood sugar.")], "Take it with meals; long-term use can lower B12."),
    class!("glp1", "GLP-1 medicine", "Diabetes & weight", false, -2.0, "Slows stomach emptying a lot: fullness, nausea and constipation are common (diarrhoea in some).", ["nausea", "reflux", "bloating"], [(Fat, 25.0, "Fatty meals sit longest with a GLP-1 medicine and make nausea worse: smaller, lower-fat meals are easier."), (Kcal, 900.0, "A large meal on a GLP-1 medicine often brings nausea or reflux: smaller meals are easier.")], ""),
    class!("insulin", "Insulin", "Diabetes & weight", false, 0.0, "", ["low_sugar"], [(Alcohol, 14.0, "Alcohol can bring low blood sugar hours later, overnight too: eat with it and check.")], ""),
    class!("sulfonylurea", "Sulfonylurea", "Diabetes & weight", false, 0.0, "", ["low_sugar"], [(Alcohol, 14.0, "Alcohol can bring low blood sugar hours later, overnight too: eat with it and check.")], ""),
    class!("sglt2", "SGLT2 inhibitor", "Diabetes & weight", false, 0.0, "", [], [(Alcohol, 28.0, "Heavy drinking with an SGLT2 medicine raises the risk of ketoacidosis.")], "Very low-carb or keto diets raise the risk of ketoacidosis with these: ask first."),
    class!("acarbose", "Acarbose", "Diabetes & weight", false, 1.5, "Undigested starch reaches the colon: gas and loose stools.", ["gas", "bloating"], [], "Treat a low with glucose tablets: table sugar works slowly with acarbose."),
    class!("diabetes_other", "Diabetes medicine", "Diabetes & weight", false, 0.0, "", [], [], ""),
    class!("orlistat", "Orlistat", "Diabetes & weight", false, 2.0, "Fat that isn't absorbed brings oily, urgent stools.", ["diarrhea", "gas"], [(Fat, 15.0, "Orlistat blocks fat: meals with more than about 15 g of fat bring oily, urgent stools.")], ""),
    // ---------------------------------------------------------------- thyroid & hormones
    class!("levothyroxine", "Thyroid hormone", "Thyroid & hormones", false, 0.0, "", [], [(Coffee, 0.3, "Take thyroid hormone with water 30–60 minutes before coffee: coffee can cut its absorption by up to a third."), (Soy, 0.5, "Soy can reduce thyroid hormone absorption: keep it steady and take the tablet 4 hours apart."), (Dairy, 0.5, "Calcium (dairy, supplements) binds thyroid hormone: keep them 4 hours apart from your tablet."), (Fiber, 10.0, "A lot of fibre can lower thyroid hormone absorption: keep your fibre steady so your dose stays right.")], ""),
    class!("antithyroid", "Antithyroid medicine", "Thyroid & hormones", false, 0.0, "", [], [(Iodine, 300.0, "Lots of iodine (kelp, seaweed) works against antithyroid medicine.")], ""),
    class!("steroid", "Corticosteroid", "Thyroid & hormones", false, 0.0, "", ["insomnia", "anxiety", "reflux"], [(Sodium, 1150.0, "Steroids make the body hold on to salt: go easy on salty food while you take them."), (Added, 25.0, "Steroids raise blood sugar: sugary food adds to it.")], "Take with food."),
    class!("bisphosphonate", "Bisphosphonate (bone)", "Thyroid & hormones", false, 0.0, "", ["reflux"], [(Coffee, 0.3, "Take it with plain water only, then wait 30–60 minutes before food or drink: coffee, juice and calcium stop it being absorbed."), (Dairy, 0.5, "Calcium (dairy) stops a bisphosphonate being absorbed: wait at least 30 minutes after the tablet.")], ""),
    class!("hormone", "Hormone", "Thyroid & hormones", false, 0.0, "", [], [], ""),
    // ---------------------------------------------------------------- allergy
    class!("antihistamine", "Antihistamine", "Allergy & histamine", false, 0.0, "", [], [(Alcohol, 14.0, ALCOHOL_SEDATION)], ""),
    class!("fexofenadine", "Antihistamine (fexofenadine)", "Allergy & histamine", false, 0.0, "", [], [(Grapefruit, 0.3, "Grapefruit (and orange and apple juice) cut fexofenadine's absorption: take it with water.")], ""),
    class!("sedating_ah", "Sedating antihistamine", "Allergy & histamine", false, -1.0, "Anticholinergic: can constipate.", ["fatigue", "brain_fog"], [(Alcohol, 7.0, ALCOHOL_SEDATION)], ""),
    class!("mast_cell", "Mast cell stabiliser", "Allergy & histamine", false, 0.0, "", [], [], "Cromolyn is taken before meals."),
    class!("allergy_other", "Allergy medicine", "Allergy & histamine", false, 0.0, "", [], [], ""),
    // ---------------------------------------------------------------- antibiotics
    class!("penicillin", "Penicillin antibiotic", "Antibiotics", false, 1.0, "Loose stools are common while taking it.", ["diarrhea", "nausea"], [], ""),
    class!("cephalosporin", "Cephalosporin antibiotic", "Antibiotics", false, 1.0, "Loose stools are common while taking it.", ["diarrhea", "nausea"], [], ""),
    class!("macrolide", "Macrolide antibiotic", "Antibiotics", false, 1.5, "Acts on the gut's motilin receptors and speeds the stomach (low-dose erythromycin is used as a prokinetic).", ["diarrhea", "nausea", "abdominal_pain"], [], ""),
    class!("tetracycline", "Tetracycline antibiotic", "Antibiotics", false, 0.5, "Can loosen stools.", ["nausea", "reflux"], [(Dairy, 0.5, "Calcium (dairy), iron and antacids bind this antibiotic: take it 2 hours apart.")], ""),
    class!("quinolone", "Quinolone antibiotic", "Antibiotics", false, 0.5, "Can loosen stools.", ["nausea"], [(Dairy, 0.5, "Calcium (dairy) binds this antibiotic: take it 2 hours before or 6 hours after."), (Caffeine, 100.0, "Ciprofloxacin slows how fast caffeine is cleared: jitters and palpitations.")], ""),
    class!("nitroimidazole", "Metronidazole / tinidazole", "Antibiotics", false, 0.5, "Can loosen stools.", ["nausea"], [(Alcohol, 0.5, "Avoid alcohol while taking it and for 3 days after (the label says so): it can bring flushing, nausea and a racing heart.")], "Leaves a metallic taste."),
    class!("clindamycin", "Clindamycin", "Antibiotics", false, 2.0, "Diarrhoea is common; severe or bloody diarrhoea needs a doctor (C. difficile).", ["diarrhea"], [], ""),
    class!("linezolid", "Linezolid", "Antibiotics", false, 0.5, "", ["diarrhea"], [(Tyramine, 6.0, "Linezolid acts like an MAOI: large amounts of tyramine can raise blood pressure.")], ""),
    class!("antifungal", "Antifungal", "Antibiotics", false, 0.0, "", ["nausea", "abdominal_pain"], [], ""),
    class!("antibiotic", "Antibiotic", "Antibiotics", false, 1.0, "Loose stools are common while taking an antibiotic.", ["diarrhea"], [], ""),
    // ---------------------------------------------------------------- supplements
    class!("magnesium_lax", "Magnesium (laxative forms)", "Supplements", true, 2.0, "Magnesium citrate and oxide draw water into the bowel: an osmotic laxative.", ["diarrhea"], [], "Binds some antibiotics and thyroid hormone: keep them apart."),
    class!("magnesium", "Magnesium (gentle forms)", "Supplements", true, 0.5, "Gentler on the bowel than citrate or oxide, but large doses can still loosen stools.", [], [], ""),
    class!("iron", "Iron", "Supplements", true, -1.5, "Constipation and dark stools are common.", ["constipation", "nausea", "abdominal_pain"], [(Coffee, 0.3, "Coffee and tea cut iron absorption: take iron 1–2 hours apart (vitamin C helps it)."), (Dairy, 0.5, "Calcium (dairy) cuts iron absorption: take iron apart from it.")], ""),
    class!("calcium", "Calcium", "Supplements", true, -1.0, "Calcium (carbonate especially) can constipate.", ["constipation", "bloating"], [], "Binds iron, thyroid hormone and some antibiotics: keep them apart."),
    class!("fibre_supp", "Fibre supplement", "Supplements", true, 1.0, "Bulks and softens stool (psyllium also firms loose ones).", ["bloating"], [], "Take with plenty of water; low-FODMAP options are psyllium, PHGG and methylcellulose."),
    class!("inulin", "Prebiotic fibre", "Supplements", true, 1.0, "Adds bulk and feeds gut bacteria.", ["bloating", "gas"], [], "Inulin, FOS and chicory root are high FODMAP: gas and bloating are common, worse with SIBO or IBS."),
    class!("probiotic", "Probiotic", "Supplements", true, 0.0, "", ["bloating"], [], "Effects depend on the strain; some people with SIBO feel worse on them."),
    class!("vitamin_c", "Vitamin C", "Supplements", true, 0.5, "Large doses (over 2 g) loosen stools.", [], [], "Helps iron absorption."),
    class!("prokinetic_herb", "Herbal prokinetic", "Supplements", true, 1.0, "Speeds stomach emptying and gut movement, gently.", [], [], ""),
    class!("peppermint_oil", "Peppermint oil", "Supplements", true, -0.5, "Relaxes the gut's muscle, easing IBS cramps.", ["reflux"], [], "Enteric-coated capsules help IBS; peppermint can worsen reflux."),
    class!("aloe", "Aloe (latex)", "Supplements", true, 1.5, "Aloe latex is a stimulant laxative.", ["abdominal_pain", "diarrhea"], [], ""),
    class!("berberine", "Berberine", "Supplements", true, -1.0, "Can constipate (it's used against diarrhoea).", ["constipation"], [], "Lowers blood sugar; interacts with many medicines (ask a pharmacist)."),
    class!("charcoal", "Activated charcoal", "Supplements", true, -1.0, "Can constipate.", ["constipation"], [], "Binds medicines too: take it at least 2 hours apart from them."),
    class!("licorice_root", "Licorice root", "Supplements", true, 0.0, "", [], [], "Real licorice raises blood pressure and lowers potassium; DGL (deglycyrrhizinated) licorice doesn't."),
    class!("st_johns", "St John's wort", "Supplements", true, 0.0, "", [], [], "Interacts with many medicines (the pill, warfarin, antidepressants, transplant drugs): check with a pharmacist."),
    class!("caffeine_supp", "Caffeine", "Supplements", true, 0.5, "Caffeine nudges the colon, less than coffee does.", ["palpitations", "anxiety", "insomnia"], [(Caffeine, 200.0, "Count the caffeine in your supplement with the caffeine in food: over 400 mg a day is more than most adults should have.")], ""),
    class!("supplement", "Supplement", "Supplements", true, 0.0, "", [], [], ""),
];

const fn d(name: &'static str, aliases: &'static [&'static str], class: &'static str) -> Drug {
    Drug { name, aliases, class, motility: None }
}

const fn dm(name: &'static str, aliases: &'static [&'static str], class: &'static str, motility: f64) -> Drug {
    Drug { name, aliases, class, motility: Some(motility) }
}

pub const DRUGS: &[Drug] = &[
    // gut
    d("Omeprazole", &["Prilosec", "Losec"], "ppi"),
    d("Esomeprazole", &["Nexium"], "ppi"),
    d("Pantoprazole", &["Protonix"], "ppi"),
    d("Lansoprazole", &["Prevacid"], "ppi"),
    d("Rabeprazole", &["Aciphex"], "ppi"),
    d("Dexlansoprazole", &["Dexilant"], "ppi"),
    d("Famotidine", &["Pepcid"], "h2"),
    d("Metoclopramide", &["Reglan", "Maxolon"], "prokinetic"),
    d("Domperidone", &["Motilium"], "prokinetic"),
    d("Prucalopride", &["Motegrity", "Resolor"], "prokinetic"),
    d("Polyethylene glycol", &["Miralax", "PEG 3350", "Movicol", "Laxido", "GlycoLax", "Restoralax"], "osmotic_lax"),
    d("Lactulose", &["Kristalose", "Duphalac", "Enulose"], "lactulose"),
    d("Senna", &["Senokot", "Sennosides", "Ex-Lax", "senna tablets"], "stimulant_lax"),
    d("Bisacodyl", &["Dulcolax", "Correctol"], "stimulant_lax"),
    d("Docusate", &["Colace", "Dioctyl", "docusate sodium"], "softener"),
    d("Linaclotide", &["Linzess", "Constella"], "secretagogue"),
    d("Plecanatide", &["Trulance"], "secretagogue"),
    d("Lubiprostone", &["Amitiza"], "secretagogue"),
    d("Tenapanor", &["Ibsrela"], "secretagogue"),
    d("Loperamide", &["Imodium"], "antidiarrheal"),
    dm("Diphenoxylate / atropine", &["Lomotil"], "antidiarrheal", -2.5),
    d("Bismuth subsalicylate", &["Pepto-Bismol", "Pepto Bismol", "Kaopectate"], "bismuth"),
    d("Dicyclomine", &["Bentyl", "dicycloverine", "Merbentyl"], "antispasmodic"),
    d("Hyoscyamine", &["Levsin", "Levbid", "NuLev"], "antispasmodic"),
    d("Hyoscine butylbromide", &["Buscopan"], "antispasmodic"),
    d("Ondansetron", &["Zofran"], "ondansetron"),
    d("Alosetron", &["Lotronex"], "ibsd"),
    dm("Eluxadoline", &["Viberzi", "Truberzi"], "ibsd", -1.5),
    d("Calcium carbonate antacid", &["Tums", "Rolaids", "Rennie"], "antacid_ca"),
    d("Aluminium hydroxide", &["aluminum hydroxide", "Amphojel"], "antacid_al"),
    d("Magnesium hydroxide", &["Milk of Magnesia", "Phillips"], "antacid_mg"),
    d("Cholestyramine", &["Questran", "Prevalite"], "bile_binder"),
    d("Colesevelam", &["Welchol"], "bile_binder"),
    d("Colestipol", &["Colestid"], "bile_binder"),
    d("Rifaximin", &["Xifaxan"], "rifaximin"),
    d("Neomycin", &[], "antibiotic"),
    d("Simethicone", &["Gas-X", "Mylicon", "Wind-Eze"], "gut_other"),
    d("Ursodiol", &["Actigall", "Urso", "ursodeoxycholic acid"], "gut_other"),
    d("Mesalamine", &["Lialda", "Asacol", "Pentasa", "mesalazine", "Apriso"], "gut_other"),
    d("Sucralfate", &["Carafate"], "antacid_al"),
    d("Lactase", &["Lactaid", "lactase enzyme"], "enzyme"),
    d("Alpha-galactosidase", &["Beano"], "enzyme"),
    d("Pancreatic enzymes", &["Creon", "Zenpep", "pancrelipase"], "enzyme"),
    d("Digestive enzymes", &["digestive enzyme"], "enzyme"),
    // heart
    d("Metoprolol", &["Lopressor", "Toprol", "Toprol XL"], "beta_blocker"),
    d("Propranolol", &["Inderal", "InnoPran"], "beta_blocker"),
    d("Atenolol", &["Tenormin"], "beta_blocker"),
    d("Carvedilol", &["Coreg"], "beta_blocker"),
    d("Bisoprolol", &["Zebeta", "Cardicor"], "beta_blocker"),
    d("Nadolol", &["Corgard"], "beta_blocker"),
    d("Nebivolol", &["Bystolic"], "beta_blocker"),
    dm("Verapamil", &["Calan", "Isoptin", "Verelan"], "ccb_rate", -2.0),
    dm("Diltiazem", &["Cardizem", "Tiazac"], "ccb_rate", -1.0),
    d("Amlodipine", &["Norvasc", "Istin"], "ccb_dhp"),
    d("Nifedipine", &["Procardia", "Adalat"], "ccb_dhp"),
    d("Felodipine", &["Plendil"], "ccb_dhp"),
    d("Lisinopril", &["Zestril", "Prinivil"], "ace"),
    d("Enalapril", &["Vasotec"], "ace"),
    d("Ramipril", &["Altace", "Tritace"], "ace"),
    d("Benazepril", &["Lotensin"], "ace"),
    d("Perindopril", &["Coversyl", "Aceon"], "ace"),
    d("Losartan", &["Cozaar"], "arb"),
    d("Valsartan", &["Diovan"], "arb"),
    d("Irbesartan", &["Avapro"], "arb"),
    d("Olmesartan", &["Benicar"], "arb"),
    d("Candesartan", &["Atacand"], "arb"),
    d("Telmisartan", &["Micardis"], "arb"),
    d("Sacubitril / valsartan", &["Entresto"], "arb"),
    d("Spironolactone", &["Aldactone"], "k_sparing"),
    d("Eplerenone", &["Inspra"], "k_sparing"),
    d("Triamterene", &["Dyrenium", "Maxzide", "Dyazide"], "k_sparing"),
    d("Amiloride", &["Midamor"], "k_sparing"),
    d("Hydrochlorothiazide", &["HCTZ", "Microzide"], "thiazide"),
    d("Chlorthalidone", &["Thalitone", "Hygroton"], "thiazide"),
    d("Indapamide", &["Lozol", "Natrilix"], "thiazide"),
    d("Furosemide", &["Lasix", "frusemide"], "loop"),
    d("Bumetanide", &["Bumex"], "loop"),
    d("Torsemide", &["Demadex", "torasemide"], "loop"),
    d("Atorvastatin", &["Lipitor"], "statin_cyp"),
    d("Simvastatin", &["Zocor"], "statin_cyp"),
    d("Lovastatin", &["Mevacor", "Altoprev"], "statin_cyp"),
    d("Rosuvastatin", &["Crestor"], "statin"),
    d("Pravastatin", &["Pravachol"], "statin"),
    d("Pitavastatin", &["Livalo"], "statin"),
    d("Ezetimibe", &["Zetia", "Ezetrol"], "ezetimibe"),
    d("Warfarin", &["Coumadin", "Jantoven"], "warfarin"),
    d("Apixaban", &["Eliquis"], "doac"),
    d("Rivaroxaban", &["Xarelto"], "doac"),
    d("Dabigatran", &["Pradaxa"], "dabigatran"),
    d("Clopidogrel", &["Plavix"], "antiplatelet"),
    d("Digoxin", &["Lanoxin"], "digoxin"),
    d("Amiodarone", &["Cordarone", "Pacerone"], "amiodarone"),
    d("Dronedarone", &["Multaq"], "dronedarone"),
    d("Flecainide", &["Tambocor"], "antiarrhythmic"),
    d("Propafenone", &["Rythmol"], "antiarrhythmic"),
    d("Sotalol", &["Betapace", "Sotacor"], "beta_blocker"),
    d("Midodrine", &["ProAmatine", "Orvaten"], "midodrine"),
    d("Fludrocortisone", &["Florinef"], "fludrocortisone"),
    d("Ivabradine", &["Corlanor", "Procoralan"], "ivabradine"),
    d("Pyridostigmine", &["Mestinon"], "pyridostigmine"),
    d("Clonidine", &["Catapres", "Kapvay"], "clonidine"),
    d("Guanfacine", &["Intuniv", "Tenex"], "clonidine"),
    d("Isosorbide mononitrate", &["Imdur", "isosorbide", "Ismo"], "nitrate"),
    d("Nitroglycerin", &["GTN", "Nitrostat", "glyceryl trinitrate"], "nitrate"),
    // pain
    d("Oxycodone", &["OxyContin", "Percocet", "Roxicodone"], "opioid"),
    d("Hydrocodone", &["Vicodin", "Norco", "Hysingla"], "opioid"),
    d("Codeine", &["Tylenol 3", "co-codamol"], "opioid"),
    dm("Tramadol", &["Ultram", "Tramal"], "opioid", -2.0),
    d("Morphine", &["MS Contin"], "opioid"),
    d("Hydromorphone", &["Dilaudid"], "opioid"),
    d("Tapentadol", &["Nucynta"], "opioid"),
    d("Buprenorphine", &["Suboxone", "Subutex", "Butrans"], "opioid"),
    d("Methadone", &["Dolophine"], "opioid"),
    d("Low-dose naltrexone", &["LDN", "naltrexone"], "gut_other"),
    d("Ibuprofen", &["Advil", "Motrin", "Nurofen"], "nsaid"),
    d("Naproxen", &["Aleve", "Naprosyn"], "nsaid"),
    d("Diclofenac", &["Voltaren", "Cataflam"], "nsaid"),
    d("Celecoxib", &["Celebrex"], "nsaid"),
    d("Meloxicam", &["Mobic"], "nsaid"),
    d("Aspirin", &["Bayer", "Ecotrin", "baby aspirin", "acetylsalicylic acid"], "aspirin"),
    d("Acetaminophen", &["Tylenol", "paracetamol", "Panadol"], "acetaminophen"),
    d("Sumatriptan", &["Imitrex", "Imigran"], "triptan"),
    d("Rizatriptan", &["Maxalt"], "triptan"),
    d("Gabapentin", &["Neurontin"], "gabapentinoid"),
    d("Pregabalin", &["Lyrica"], "gabapentinoid"),
    d("Cyclobenzaprine", &["Flexeril"], "muscle_relaxant"),
    d("Methocarbamol", &["Robaxin"], "muscle_relaxant"),
    // mental health & sleep
    dm("Sertraline", &["Zoloft", "Lustral"], "ssri", 1.0),
    d("Fluoxetine", &["Prozac"], "ssri"),
    d("Escitalopram", &["Lexapro", "Cipralex"], "ssri"),
    d("Citalopram", &["Celexa", "Cipramil"], "ssri"),
    dm("Paroxetine", &["Paxil", "Seroxat"], "ssri", -0.5),
    d("Fluvoxamine", &["Luvox"], "ssri"),
    d("Vortioxetine", &["Trintellix"], "ssri"),
    d("Duloxetine", &["Cymbalta"], "snri"),
    d("Venlafaxine", &["Effexor"], "snri"),
    d("Desvenlafaxine", &["Pristiq"], "snri"),
    d("Amitriptyline", &["Elavil"], "tca"),
    d("Nortriptyline", &["Pamelor", "Aventyl"], "tca"),
    d("Imipramine", &["Tofranil"], "tca"),
    d("Desipramine", &["Norpramin"], "tca"),
    d("Doxepin", &["Silenor", "Sinequan"], "tca"),
    d("Phenelzine", &["Nardil"], "maoi"),
    d("Tranylcypromine", &["Parnate"], "maoi"),
    d("Isocarboxazid", &["Marplan"], "maoi"),
    d("Selegiline", &["Emsam", "Eldepryl", "Zelapar"], "maoi"),
    d("Rasagiline", &["Azilect"], "maoi"),
    d("Bupropion", &["Wellbutrin", "Zyban"], "bupropion"),
    d("Mirtazapine", &["Remeron"], "mental_other"),
    d("Trazodone", &["Desyrel"], "sleep_drug"),
    d("Lithium", &["Lithobid", "Priadel", "lithium carbonate"], "lithium"),
    d("Lamotrigine", &["Lamictal"], "mental_other"),
    d("Quetiapine", &["Seroquel"], "antipsychotic"),
    d("Olanzapine", &["Zyprexa"], "antipsychotic"),
    d("Risperidone", &["Risperdal"], "antipsychotic"),
    d("Aripiprazole", &["Abilify"], "antipsychotic"),
    d("Clozapine", &["Clozaril"], "clozapine"),
    d("Alprazolam", &["Xanax"], "benzo"),
    d("Lorazepam", &["Ativan"], "benzo"),
    d("Clonazepam", &["Klonopin", "Rivotril"], "benzo"),
    d("Diazepam", &["Valium"], "benzo"),
    d("Zolpidem", &["Ambien", "Stilnox"], "sleep_drug"),
    d("Eszopiclone", &["Lunesta"], "sleep_drug"),
    d("Zopiclone", &["Imovane", "Zimovane"], "sleep_drug"),
    d("Amphetamine", &["Adderall", "Mydayis", "dextroamphetamine", "Dexedrine"], "amphetamine"),
    d("Lisdexamfetamine", &["Vyvanse", "Elvanse"], "amphetamine"),
    d("Methylphenidate", &["Ritalin", "Concerta", "Focalin", "dexmethylphenidate"], "methylphenidate"),
    d("Atomoxetine", &["Strattera"], "mental_other"),
    d("Buspirone", &["Buspar"], "buspirone"),
    d("Hydroxyzine", &["Atarax", "Vistaril"], "sedating_ah"),
    // diabetes & weight
    d("Metformin", &["Glucophage", "Glumetza", "Fortamet"], "metformin"),
    d("Semaglutide", &["Ozempic", "Wegovy", "Rybelsus"], "glp1"),
    d("Tirzepatide", &["Mounjaro", "Zepbound"], "glp1"),
    d("Liraglutide", &["Victoza", "Saxenda"], "glp1"),
    d("Dulaglutide", &["Trulicity"], "glp1"),
    d("Exenatide", &["Byetta", "Bydureon"], "glp1"),
    d("Insulin", &["Lantus", "Humalog", "Novolog", "Levemir", "Tresiba", "Basaglar", "Toujeo", "insulin glargine", "insulin lispro", "insulin aspart"], "insulin"),
    d("Glipizide", &["Glucotrol"], "sulfonylurea"),
    d("Glimepiride", &["Amaryl"], "sulfonylurea"),
    d("Glyburide", &["glibenclamide", "Diabeta"], "sulfonylurea"),
    d("Gliclazide", &["Diamicron"], "sulfonylurea"),
    d("Empagliflozin", &["Jardiance"], "sglt2"),
    d("Dapagliflozin", &["Farxiga", "Forxiga"], "sglt2"),
    d("Canagliflozin", &["Invokana"], "sglt2"),
    d("Sitagliptin", &["Januvia"], "diabetes_other"),
    d("Linagliptin", &["Tradjenta", "Trajenta"], "diabetes_other"),
    d("Pioglitazone", &["Actos"], "diabetes_other"),
    d("Acarbose", &["Precose", "Glucobay"], "acarbose"),
    d("Orlistat", &["Xenical", "Alli"], "orlistat"),
    // thyroid & hormones
    d("Levothyroxine", &["Synthroid", "Levoxyl", "Unithroid", "Tirosint", "Euthyrox", "Eltroxin", "thyroxine", "T4"], "levothyroxine"),
    d("Liothyronine", &["Cytomel", "T3"], "levothyroxine"),
    d("Desiccated thyroid", &["Armour Thyroid", "NP Thyroid", "Nature-Throid"], "levothyroxine"),
    d("Methimazole", &["Tapazole", "thiamazole"], "antithyroid"),
    d("Carbimazole", &["Neo-Mercazole"], "antithyroid"),
    d("Propylthiouracil", &["PTU"], "antithyroid"),
    d("Prednisone", &["Deltasone", "Rayos"], "steroid"),
    d("Prednisolone", &["Orapred", "Pediapred"], "steroid"),
    d("Methylprednisolone", &["Medrol"], "steroid"),
    d("Dexamethasone", &["Decadron"], "steroid"),
    d("Hydrocortisone", &["Cortef"], "steroid"),
    d("Budesonide", &["Entocort", "Uceris", "Pulmicort"], "steroid"),
    d("Alendronate", &["Fosamax"], "bisphosphonate"),
    d("Risedronate", &["Actonel", "Atelvia"], "bisphosphonate"),
    d("Ibandronate", &["Boniva"], "bisphosphonate"),
    d("Birth control pill", &["the pill", "oral contraceptive", "contraceptive pill", "combined pill", "mini pill"], "hormone"),
    d("Estradiol", &["Estrace", "HRT", "estrogen", "oestrogen", "Vivelle"], "hormone"),
    d("Progesterone", &["Prometrium", "Utrogestan"], "hormone"),
    d("Testosterone", &["AndroGel", "Testim"], "hormone"),
    // allergy & histamine
    d("Cetirizine", &["Zyrtec"], "antihistamine"),
    d("Levocetirizine", &["Xyzal"], "antihistamine"),
    d("Loratadine", &["Claritin", "Clarityn"], "antihistamine"),
    d("Desloratadine", &["Clarinex", "Aerius"], "antihistamine"),
    d("Fexofenadine", &["Allegra", "Telfast"], "fexofenadine"),
    d("Diphenhydramine", &["Benadryl", "ZzzQuil", "Unisom SleepGels"], "sedating_ah"),
    d("Chlorpheniramine", &["Chlor-Trimeton", "Piriton", "chlorphenamine"], "sedating_ah"),
    d("Doxylamine", &["Unisom"], "sedating_ah"),
    d("Cromolyn", &["Gastrocrom", "sodium cromoglicate", "Nalcrom", "cromolyn sodium"], "mast_cell"),
    d("Ketotifen", &["Zaditor", "Zaditen"], "mast_cell"),
    d("Montelukast", &["Singulair"], "allergy_other"),
    d("Epinephrine auto-injector", &["EpiPen", "Auvi-Q", "adrenaline"], "allergy_other"),
    // antibiotics
    d("Amoxicillin", &["Amoxil"], "penicillin"),
    dm("Amoxicillin / clavulanate", &["Augmentin", "co-amoxiclav"], "penicillin", 2.0),
    d("Penicillin", &["penicillin V", "Pen VK"], "penicillin"),
    d("Cephalexin", &["Keflex", "cefalexin"], "cephalosporin"),
    d("Cefdinir", &["Omnicef"], "cephalosporin"),
    d("Cefuroxime", &["Ceftin", "Zinnat"], "cephalosporin"),
    d("Azithromycin", &["Zithromax", "Z-Pak", "Zpack"], "macrolide"),
    d("Clarithromycin", &["Biaxin", "Klacid"], "macrolide"),
    dm("Erythromycin", &["Ery-Tab", "E-Mycin"], "macrolide", 2.0),
    d("Doxycycline", &["Vibramycin", "Doryx"], "tetracycline"),
    d("Minocycline", &["Minocin", "Solodyn"], "tetracycline"),
    d("Tetracycline", &[], "tetracycline"),
    d("Ciprofloxacin", &["Cipro", "Ciproxin"], "quinolone"),
    d("Levofloxacin", &["Levaquin", "Tavanic"], "quinolone"),
    d("Moxifloxacin", &["Avelox"], "quinolone"),
    d("Metronidazole", &["Flagyl"], "nitroimidazole"),
    d("Tinidazole", &["Tindamax"], "nitroimidazole"),
    d("Clindamycin", &["Cleocin", "Dalacin"], "clindamycin"),
    d("Linezolid", &["Zyvox"], "linezolid"),
    d("Nitrofurantoin", &["Macrobid", "Macrodantin"], "antibiotic"),
    d("Trimethoprim / sulfamethoxazole", &["Bactrim", "Septra", "co-trimoxazole", "TMP-SMX"], "antibiotic"),
    d("Fluconazole", &["Diflucan"], "antifungal"),
    d("Nystatin", &[], "antifungal"),
    // supplements
    d("Magnesium citrate", &["Mag citrate", "Natural Calm"], "magnesium_lax"),
    d("Magnesium oxide", &["Mag-Ox", "Mag oxide"], "magnesium_lax"),
    d("Epsom salt", &["magnesium sulfate", "magnesium sulphate"], "magnesium_lax"),
    d("Magnesium glycinate", &["magnesium bisglycinate"], "magnesium"),
    d("Magnesium (other forms)", &["magnesium", "magnesium malate", "magnesium threonate", "magnesium taurate", "Magtein"], "magnesium"),
    d("Iron (ferrous sulfate)", &["ferrous sulfate", "ferrous sulphate", "iron", "iron tablets", "iron supplement", "Feosol", "Slow Fe"], "iron"),
    d("Iron (ferrous gluconate)", &["ferrous gluconate", "ferrous fumarate", "Ferretts"], "iron"),
    dm("Iron bisglycinate", &["gentle iron", "iron chelate", "ferrous bisglycinate"], "iron", -0.5),
    d("Calcium carbonate", &["calcium", "Caltrate", "Os-Cal", "calcium supplement"], "calcium"),
    dm("Calcium citrate", &["Citracal"], "calcium", -0.5),
    d("Psyllium", &["Metamucil", "psyllium husk", "Konsyl", "Fybogel", "ispaghula"], "fibre_supp"),
    d("Methylcellulose", &["Citrucel"], "fibre_supp"),
    d("Wheat dextrin", &["Benefiber"], "fibre_supp"),
    d("PHGG", &["partially hydrolyzed guar gum", "Sunfiber", "guar gum"], "fibre_supp"),
    d("Glucomannan", &["konjac", "konjac root"], "fibre_supp"),
    d("Inulin", &["FOS", "fructooligosaccharides", "chicory root fiber", "prebiotic"], "inulin"),
    d("Probiotic", &["probiotics", "Align", "Culturelle", "VSL#3", "Florastor", "Saccharomyces boulardii", "lactobacillus", "bifidobacterium"], "probiotic"),
    d("Vitamin C", &["ascorbic acid", "Emergen-C", "Ester-C"], "vitamin_c"),
    d("Vitamin D", &["vitamin D3", "cholecalciferol", "D3"], "supplement"),
    d("Vitamin B12", &["B12", "cobalamin", "methylcobalamin", "cyanocobalamin"], "supplement"),
    d("B complex", &["vitamin B complex", "B vitamins"], "supplement"),
    d("Folate", &["folic acid", "methylfolate", "L-methylfolate"], "supplement"),
    dm("Multivitamin", &["multi", "multivitamins", "prenatal vitamin", "prenatal", "One A Day", "Centrum"], "supplement", -0.3),
    d("Fish oil", &["omega-3", "omega 3", "cod liver oil", "krill oil"], "supplement"),
    d("Zinc", &["zinc gluconate", "zinc picolinate"], "supplement"),
    d("Selenium", &[], "supplement"),
    d("Potassium", &["potassium chloride", "K-Dur", "Klor-Con", "potassium citrate"], "supplement"),
    d("Electrolytes", &["salt tablets", "electrolyte tablets", "LMNT", "Liquid IV", "Nuun", "oral rehydration salts", "SaltStick"], "supplement"),
    d("Melatonin", &[], "supplement"),
    d("Turmeric", &["curcumin"], "supplement"),
    d("Quercetin", &[], "supplement"),
    d("DAO enzyme", &["diamine oxidase", "DAOsin", "Histame", "Umbrellux DAO"], "supplement"),
    d("L-glutamine", &["glutamine"], "supplement"),
    d("Collagen", &["collagen peptides", "Vital Proteins"], "supplement"),
    d("Creatine", &["creatine monohydrate"], "supplement"),
    d("Ashwagandha", &[], "supplement"),
    d("CoQ10", &["coenzyme Q10", "ubiquinol"], "supplement"),
    d("Biotin", &[], "supplement"),
    d("Oregano oil", &["oil of oregano"], "supplement"),
    d("Allicin", &["Allimed", "garlic extract"], "supplement"),
    d("Ginger capsules", &["ginger supplement", "ginger extract"], "prokinetic_herb"),
    d("Iberogast", &["STW 5"], "prokinetic_herb"),
    d("Motility Activator", &["MotilPro", "Motility Pro"], "prokinetic_herb"),
    d("Peppermint oil capsules", &["IBgard", "Colpermin", "peppermint oil"], "peppermint_oil"),
    d("Aloe vera", &["aloe", "aloe latex"], "aloe"),
    d("Berberine", &[], "berberine"),
    d("Activated charcoal", &["charcoal"], "charcoal"),
    d("Licorice root", &["liquorice root", "licorice extract"], "licorice_root"),
    dm("DGL licorice", &["deglycyrrhizinated licorice", "DGL"], "supplement", 0.0),
    d("St John's wort", &["hypericum"], "st_johns"),
    d("Caffeine pills", &["caffeine", "NoDoz", "Vivarin", "caffeine tablets", "pre-workout"], "caffeine_supp"),
];

pub fn class(id: &str) -> Option<&'static Class> {
    CLASSES.iter().find(|c| c.id == id)
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The drug a name stands for: the list's name or one of its aliases, in
/// any case, or a name that starts with one ("Metformin ER 500").
pub fn lookup(name: &str) -> Option<&'static Drug> {
    let n = norm(name);
    if n.is_empty() {
        return None;
    }
    let names = |dr: &'static Drug| std::iter::once(dr.name).chain(dr.aliases.iter().copied()).map(norm);
    // With or without its hyphens and spaces: "Gas X", "gas-x".
    let closed = n.replace(' ', "");
    if let Some(dr) = DRUGS.iter().find(|dr| names(dr).any(|a| a == n || a.replace(' ', "") == closed)) {
        return Some(dr);
    }
    // "metformin er 500 mg", "zoloft 50": the longest name it begins with.
    DRUGS
        .iter()
        .flat_map(|dr| names(dr).map(move |a| (dr, a)))
        .filter(|(_, a)| a.len() >= 3 && n.starts_with(a.as_str()) && n[a.len()..].starts_with(' '))
        .max_by_key(|(_, a)| a.len())
        .map(|(dr, _)| dr)
}

impl Drug {
    pub fn class(&self) -> &'static Class {
        class(self.class).expect("every drug's class is listed")
    }
    pub fn motility(&self) -> f64 {
        self.motility.unwrap_or(self.class().motility)
    }
}

/// Speeds / slows, in words.
pub fn motility_word(m: f64) -> &'static str {
    match m {
        x if x >= 2.0 => "Speeds the gut up a lot",
        x if x >= 0.9 => "Speeds the gut up",
        x if x > 0.0 => "Can speed the gut up a little",
        x if x <= -2.0 => "Slows the gut down a lot",
        x if x <= -0.9 => "Slows the gut down",
        x if x < 0.0 => "Can slow the gut down a little",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_exists_and_names_are_unique() {
        for dr in DRUGS {
            assert!(class(dr.class).is_some(), "{} → {}", dr.name, dr.class);
        }
        let mut seen = std::collections::HashSet::new();
        for dr in DRUGS {
            for a in std::iter::once(dr.name).chain(dr.aliases.iter().copied()) {
                assert!(seen.insert(norm(a)), "{a} is listed twice");
            }
        }
        for c in CLASSES {
            assert!(GROUPS.contains(&c.group), "{}", c.group);
            for e in c.effects {
                assert!(crate::symptoms::by_id(e).is_some(), "{} → {e}", c.id);
            }
        }
    }

    #[test]
    fn lookups() {
        assert_eq!(lookup("miralax").unwrap().name, "Polyethylene glycol");
        assert_eq!(lookup("Zoloft 50 mg").unwrap().name, "Sertraline");
        assert_eq!(lookup("ozempic").unwrap().class, "glp1");
        assert_eq!(lookup("St. John's Wort").unwrap().class, "st_johns");
        assert!(lookup("grandma's tonic").is_none());
        assert_eq!(lookup("Gas X").unwrap().name, "Simethicone");
        // Each in its own class: a blood thinner isn't for the heart's rhythm.
        for (name, label) in [
            ("Pradaxa", "Anticoagulant (dabigatran)"), ("Plavix", "Antiplatelet"), ("Zetia", "Cholesterol absorption inhibitor"),
            ("Diflucan", "Antifungal"), ("Nystatin", "Antifungal"), ("Multaq", "Antiarrhythmic"),
        ] {
            assert_eq!(lookup(name).unwrap().class().label, label, "{name}");
        }
        assert!(lookup("Multaq").unwrap().motility() > 0.0 && lookup("Pacerone").unwrap().motility() < 0.0);
        assert!(lookup("Iron bisglycinate").unwrap().motility() > lookup("ferrous sulfate").unwrap().motility());
    }
}
