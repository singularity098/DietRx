//! The conditions and diets DietRx scores meals for, and how each one weighs
//! the triggers in a meal.
//!
//! A rule turns an amount into points of harm on a 1–10 scale:
//!
//!   points = max × (1 − ½^((amount − above) / half))
//!
//! so `half` is the amount that does half the damage the trigger can do, and
//! more keeps adding less and less. A `floor` makes the mere presence of a
//! trigger count (any gluten is a 10 for a coeliac): it applies when a food
//! in the meal has at least `floor_at` of it in a normal serving, however
//! little of that food was eaten. Benefits (a negative max) take points off.
//!
//! The thresholds come from the research behind each diet: Monash
//! University's FODMAP cut-offs, the 20 ppm gluten limit, MAOI tyramine
//! limits (6 mg a serving), the 400 mg/day caffeine guidance, WHO sugar
//! and sodium limits, published purine and oxalate diets, and so on.

use std::sync::OnceLock;

use crate::triggers::T;

#[derive(Debug, Clone)]
pub struct Rule {
    pub t: T,
    /// Points at most (negative: a benefit, points taken off).
    pub max: f64,
    pub half: f64,
    /// Only what's beyond this counts.
    pub above: f64,
    pub floor: f64,
    pub floor_at: f64,
    /// What this trigger is, for this condition: "fructans (a FODMAP)".
    pub why: &'static str,
}

fn harm(t: T, max: f64, half: f64, why: &'static str) -> Rule {
    Rule { t, max, half, above: 0.0, floor: 0.0, floor_at: f64::INFINITY, why }
}

fn good(t: T, max: f64, half: f64, why: &'static str) -> Rule {
    Rule { t, max: -max, half, above: 0.0, floor: 0.0, floor_at: f64::INFINITY, why }
}

impl Rule {
    fn above(mut self, a: f64) -> Rule {
        self.above = a;
        self
    }
    /// Present at all (at least `at` in a serving of some food): never below `floor`.
    fn floor(mut self, floor: f64, at: f64) -> Rule {
        self.floor = floor;
        self.floor_at = at;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Condition {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub about: &'static str,
    pub rules: Vec<Rule>,
    /// Said when the meal has this trigger.
    pub notes: Vec<(T, &'static str)>,
}

pub const GROUPS: [&str; 7] = [
    "Diets",
    "Allergies & intolerances",
    "Gut",
    "Heart & circulation",
    "Headaches & histamine",
    "Skin & sinuses",
    "Metabolism & hormones",
];

static ALL: OnceLock<Vec<Condition>> = OnceLock::new();

pub fn all() -> &'static [Condition] {
    ALL.get_or_init(build)
}

pub fn by_id(id: &str) -> Option<&'static Condition> {
    all().iter().find(|c| c.id == id)
}

fn c(id: &'static str, name: &'static str, group: &'static str, about: &'static str, rules: Vec<Rule>, notes: Vec<(T, &'static str)>) -> Condition {
    Condition { id, name, group, about, rules, notes }
}

const CAFFEINE_TAPER: &str = "Cutting back on caffeine? Taper over one to two weeks (about a quarter less every few days): stopping suddenly brings withdrawal headaches and fatigue, and can set off palpitations in some people.";

fn build() -> Vec<Condition> {
    use T::*;
    vec![
        // ------------------------------------------------------------ diets
        c("vegan", "Vegan", "Diets",
          "No animal products at all: meat, fish, dairy, eggs, honey, gelatin and the less obvious ones (carmine, shellac, lanolin vitamin D3, casein, whey).",
          vec![
              harm(Meat, 9.0, 0.05, "meat or poultry").floor(10.0, 0.1),
              harm(Fish, 9.0, 0.05, "fish").floor(10.0, 0.1),
              harm(Shellfish, 9.0, 0.05, "shellfish").floor(10.0, 0.1),
              harm(Slaughter, 9.0, 0.05, "animal by-products (gelatin, lard, rennet, carmine, broth)").floor(10.0, 0.1),
              harm(Dairy, 9.0, 0.05, "dairy").floor(10.0, 0.1),
              harm(Egg, 9.0, 0.05, "egg").floor(10.0, 0.1),
              harm(Honey, 8.0, 0.05, "honey").floor(9.0, 0.3),
              harm(Animal, 6.0, 0.1, "animal-derived additives (shellac, beeswax, lanolin D3, L-cysteine)").floor(7.0, 0.1),
              harm(MaybeAnimal, 2.0, 0.5, "ingredients that may be animal-derived (natural flavours, enzymes)").floor(3.0, 0.5),
          ],
          vec![(MaybeAnimal, "\"Natural flavours\", \"enzymes\" and mono- and diglycerides can be plant or animal: only the maker knows. Look for a vegan label.")]),
        c("vegetarian", "Vegetarian", "Diets",
          "No meat, poultry or fish, nor what comes from slaughter: gelatin, lard, animal rennet (in Parmesan), carmine, fish sauce, anchovy in Worcestershire and Caesar.",
          vec![
              harm(Meat, 9.0, 0.05, "meat or poultry").floor(10.0, 0.1),
              harm(Fish, 9.0, 0.05, "fish").floor(10.0, 0.1),
              harm(Shellfish, 9.0, 0.05, "shellfish").floor(10.0, 0.1),
              harm(Slaughter, 9.0, 0.05, "slaughter by-products (gelatin, lard, animal rennet, carmine, meat broth)").floor(9.0, 0.3),
              harm(MaybeAnimal, 1.5, 0.5, "ingredients that may be animal-derived (natural flavours, enzymes)").floor(2.0, 0.5),
          ],
          vec![]),
        c("low_carb", "Low carb / keto", "Diets",
          "Keeps net carbohydrate (carbs minus fibre) low: under about 20–50 g a day for keto.",
          vec![harm(NetCarbs, 9.0, 15.0, "net carbs").above(5.0)],
          vec![]),

        // ------------------------------------------------ allergies & intolerances
        c("dairy_free", "Dairy free", "Allergies & intolerances",
          "No milk in any form: milk, butter, cheese, cream, yogurt, and the label names — casein, caseinate, whey, milk solids, lactose, lactalbumin. \"Non-dairy\" creamers usually contain casein.",
          vec![
              harm(Dairy, 9.0, 0.05, "milk protein (casein, whey)").floor(9.0, 0.1),
              harm(Lactose, 7.0, 0.5, "lactose (milk sugar)").floor(8.0, 0.5),
          ],
          vec![]),
        c("lactose", "Lactose intolerance", "Allergies & intolerances",
          "Lactose is what matters, and how much: most people with lactose intolerance handle up to about 12 g at once (a cup of milk) with food. Hard cheeses and butter are nearly lactose-free; milk, ice cream and soft cheeses are not.",
          vec![harm(Lactose, 9.0, 5.0, "lactose")],
          vec![]),
        c("gluten_free", "Gluten free / coeliac", "Allergies & intolerances",
          "No wheat, barley, rye or their relatives (spelt, kamut, farro, triticale), including malt, brewer's yeast, soy sauce, seitan, couscous, beer and most oats. A coeliac reacts to as little as 10–50 mg a day, so traces count.",
          vec![harm(Gluten, 9.0, 10.0, "gluten").floor(10.0, 10.0)],
          vec![]),
        c("egg_free", "Egg free", "Allergies & intolerances",
          "No eggs or egg ingredients: mayonnaise, meringue, most fresh pasta and baked goods, and the label names albumin, lysozyme, ovalbumin and other \"ov-\" words.",
          vec![harm(Egg, 9.0, 0.05, "egg").floor(10.0, 0.1)],
          vec![]),
        c("soy_free", "Soy free", "Allergies & intolerances",
          "No soy: tofu, tempeh, edamame, soy milk, soy sauce, miso, soy protein and textured vegetable protein. Highly refined soybean oil and soy lecithin are tolerated by most people with a soy allergy.",
          vec![harm(Soy, 9.0, 0.3, "soy").floor(9.0, 0.5)],
          vec![]),
        c("nut_free", "Peanut & tree nut free", "Allergies & intolerances",
          "No peanuts or tree nuts (almonds, cashews, walnuts, pecans, pistachios, hazelnuts, Brazil nuts, macadamias), including nut butters, marzipan, pesto, praline and nut milks.",
          vec![
              harm(Peanut, 9.0, 0.05, "peanut").floor(10.0, 0.1),
              harm(Treenut, 9.0, 0.05, "tree nuts").floor(10.0, 0.1),
          ],
          vec![]),
        c("seafood_free", "Fish & shellfish free", "Allergies & intolerances",
          "No fish or shellfish, including the hidden ones: fish sauce, Worcestershire sauce and Caesar dressing (anchovies), oyster sauce, shrimp paste in Thai curry pastes, surimi, dashi and fish-oil omega-3.",
          vec![
              harm(Fish, 9.0, 0.05, "fish").floor(10.0, 0.1),
              harm(Shellfish, 9.0, 0.05, "shellfish").floor(10.0, 0.1),
          ],
          vec![]),
        c("nightshade", "Nightshade free", "Allergies & intolerances",
          "No tomatoes, potatoes (not sweet potatoes), peppers and chillies, eggplant, paprika, cayenne, goji or tomatillos — often avoided in autoimmune protocol (AIP) diets and for some arthritis. Black pepper isn't a nightshade.",
          vec![harm(Nightshade, 9.0, 0.3, "nightshades").floor(7.0, 0.5)],
          vec![]),

        // ------------------------------------------------------------- gut
        c("sibo", "SIBO", "Gut",
          "Small intestinal bacterial overgrowth: carbohydrates the small intestine absorbs poorly feed the bacteria — FODMAPs above all (fructans, GOS, lactose, excess fructose, sugar alcohols) and added prebiotic fibres like inulin. Spacing meals 4–5 hours apart lets the gut's cleansing waves (the migrating motor complex) sweep through.",
          vec![
              harm(Fructan, 7.0, 0.4, "fructans (fermentable carbs)"),
              harm(Gos, 7.0, 0.3, "GOS (the gassy carbs in beans)"),
              harm(Lactose, 6.0, 4.0, "lactose"),
              harm(Fructose, 6.0, 0.6, "excess fructose"),
              harm(Sorbitol, 7.0, 0.4, "sorbitol (a sugar alcohol)"),
              harm(Mannitol, 7.0, 0.4, "mannitol (a sugar alcohol)"),
              harm(Polyol, 7.0, 0.6, "sugar alcohols"),
              harm(Prebiotic, 8.0, 1.0, "added prebiotic fibre (inulin, chicory root)"),
              harm(Fiber, 3.0, 10.0, "a lot of fermentable fibre").above(6.0),
              harm(Added, 3.0, 25.0, "added sugar"),
              harm(Alcohol, 4.0, 14.0, "alcohol (slows gut motility)"),
              harm(Starch, 2.0, 60.0, "a lot of starch").above(30.0),
              good(Coffee, 1.0, 1.0, "coffee (a gut stimulant)"),
              good(Ginger, 1.0, 1.0, "ginger (a gentle prokinetic)"),
          ],
          vec![
              (Coffee, "Coffee is a prokinetic: it gets the gut moving, which helps clear the small intestine — one of the few things on the menu that helps SIBO."),
              (Ginger, "Ginger is a natural prokinetic: it speeds stomach emptying and gut movement, which helps with SIBO."),
          ]),
        c("h2s_sibo", "Hydrogen sulfide SIBO", "Gut",
          "In hydrogen sulfide SIBO, gut microbes turn sulfur into H₂S gas (rotten-egg smell, diarrhoea, fatigue). A low-sulfur diet limits eggs, meat, dairy and whey, cruciferous vegetables, garlic and onion, legumes, sulfite preservatives and supplements like NAC and taurine — on top of the usual SIBO carbohydrates.",
          vec![
              harm(Sulfur, 8.0, 1.0, "sulfur-rich foods"),
              harm(Sulfite, 6.0, 1.0, "sulfites"),
              harm(Fructan, 5.0, 0.5, "fructans (fermentable carbs)"),
              harm(Gos, 5.0, 0.4, "GOS (fermentable carbs)"),
              harm(Lactose, 4.0, 5.0, "lactose"),
              harm(Sorbitol, 5.0, 0.5, "sorbitol"),
              harm(Mannitol, 5.0, 0.5, "mannitol"),
              harm(Polyol, 5.0, 0.8, "sugar alcohols"),
              harm(Prebiotic, 6.0, 1.5, "added prebiotic fibre"),
              harm(Alcohol, 4.0, 14.0, "alcohol"),
          ],
          vec![(Dairy, "Milk proteins, whey above all, are rich in the sulfur amino acid cysteine.")]),
        c("low_fodmap", "Low FODMAP / IBS", "Gut",
          "Monash University's diet for IBS: limits Fermentable Oligo- (fructans, GOS), Di- (lactose), Mono-saccharides (excess fructose) And Polyols (sorbitol, mannitol, xylitol…). It's the dose that counts: many foods are fine in small servings.",
          vec![
              harm(Fructan, 8.0, 0.3, "fructans (a FODMAP)"),
              harm(Gos, 8.0, 0.25, "GOS (a FODMAP)"),
              harm(Lactose, 7.0, 2.0, "lactose (a FODMAP)"),
              harm(Fructose, 7.0, 0.3, "excess fructose (a FODMAP)"),
              harm(Sorbitol, 8.0, 0.25, "sorbitol (a polyol FODMAP)"),
              harm(Mannitol, 8.0, 0.25, "mannitol (a polyol FODMAP)"),
              harm(Polyol, 7.0, 0.4, "sugar alcohols (polyol FODMAPs)"),
              harm(Prebiotic, 8.0, 0.5, "added prebiotic fibre (inulin, chicory root)"),
          ],
          vec![]),
        c("gerd", "Acid reflux / GERD", "Gut",
          "Reflux is worse after fatty or large meals and with things that relax the valve at the top of the stomach or irritate the oesophagus: alcohol, caffeine and coffee, chocolate, mint, citrus and tomato, chilli, fizzy drinks, onion and garlic.",
          vec![
              harm(Fat, 6.0, 20.0, "a fatty meal").above(15.0),
              harm(Alcohol, 6.0, 14.0, "alcohol"),
              harm(Caffeine, 4.0, 150.0, "caffeine"),
              harm(Coffee, 3.0, 1.0, "coffee (acidic, even decaf)"),
              harm(Cocoa, 5.0, 1.0, "chocolate"),
              harm(Mint, 5.0, 1.0, "mint"),
              harm(Acidic, 5.0, 1.0, "acidic foods (citrus, tomato, vinegar)"),
              harm(Capsaicin, 5.0, 1.0, "chilli heat"),
              harm(Carbonation, 4.0, 1.0, "fizzy drinks"),
              harm(Allium, 3.0, 1.0, "onion and garlic"),
              harm(Kcal, 4.0, 400.0, "a big meal").above(700.0),
              good(Ginger, 0.5, 1.0, "ginger"),
          ],
          vec![]),
        c("sucrose", "Sucrose (table sugar)", "Gut",
          "For sucrose intolerance (congenital sucrase-isomaltase deficiency, CSID) or simply avoiding table sugar. Sucrose hides in cane juice, beet sugar, molasses, maple syrup and coconut sugar, and occurs naturally in many fruits and vegetables (mango, pineapple, oranges, peas, carrots, beets, dates). Honey and glucose syrups have little.",
          vec![
              harm(Sucrose, 9.0, 5.0, "sucrose"),
              harm(Starch, 2.0, 40.0, "starch (also hard for many with CSID)").above(15.0),
          ],
          vec![(Starch, "Many people with CSID also struggle with starch (isomaltase is part of the same enzyme); the sacrosidase enzyme (Sucraid) helps with sucrose only.")]),
        c("gallbladder", "Gallbladder / low fat", "Gut",
          "Gallbladder problems (gallstones, after removal) and pancreatitis call for lower-fat meals: a lot of fat at once triggers pain and loose stools.",
          vec![harm(Fat, 8.0, 15.0, "fat").above(10.0)],
          vec![]),

        // ------------------------------------------------- heart & circulation
        c("dysautonomia", "Dysautonomia / POTS", "Heart & circulation",
          "With POTS and other dysautonomias, blood pools easily. Big or carb-heavy meals pull blood to the gut (dizziness, a racing heart after eating); alcohol widens blood vessels; caffeine is mixed. Salt and fluids help, by expanding blood volume.",
          vec![
              harm(Alcohol, 8.0, 10.0, "alcohol (widens blood vessels, dehydrates)"),
              harm(Gl, 6.0, 30.0, "a big carbohydrate load (blood pools in the gut after eating)").above(10.0),
              harm(Kcal, 5.0, 400.0, "a big meal").above(600.0),
              harm(Caffeine, 4.0, 150.0, "caffeine (raises heart rate, mildly diuretic)").above(100.0),
              harm(Stimulant, 6.0, 1.0, "stimulants"),
              good(Sodium, 2.0, 1000.0, "salt (helps hold fluid in the blood)"),
              good(Fluid, 1.0, 500.0, "fluids"),
          ],
          vec![
              (Caffeine, "Caffeine cuts both ways with POTS: it tightens blood vessels, which helps some people, but raises heart rate and is a mild diuretic for others. If you have it, add water and salt."),
              (Sodium, "Salt is usually encouraged with POTS (often 3–10 g a day, on medical advice) to expand blood volume."),
          ]),
        c("arrhythmia", "Heart arrhythmia", "Heart & circulation",
          "For AFib, PVCs and other rhythm problems: alcohol is the clearest dietary trigger (\"holiday heart\"), followed by large doses of caffeine and stimulants (energy drinks, pre-workouts), real licorice, very large meals and high sodium. Moderate coffee is not a trigger for most people.",
          vec![
              harm(Alcohol, 8.0, 14.0, "alcohol (the clearest dietary trigger of AFib)"),
              harm(Caffeine, 6.0, 200.0, "a large dose of caffeine").above(300.0),
              harm(Stimulant, 9.0, 1.0, "stimulants (energy drinks, pre-workouts, synephrine)"),
              harm(Licorice, 7.0, 1.0, "real licorice (lowers potassium)"),
              harm(Sodium, 4.0, 800.0, "a lot of sodium").above(800.0),
              harm(Kcal, 3.0, 600.0, "a very large meal").above(900.0),
              harm(Added, 2.0, 25.0, "a lot of sugar").above(25.0),
              harm(Glutamate, 2.0, 1500.0, "a lot of free glutamate (MSG)"),
              good(Omega3, 1.5, 1.0, "omega-3 fats (fish)"),
              good(Potassium, 0.7, 600.0, "potassium"),
              good(Coffee, 0.6, 1.0, "moderate coffee"),
          ],
          vec![
              (Caffeine, "Large studies link 1–3 cups of coffee a day with lower, not higher, rates of AFib and other arrhythmias; energy drinks and big doses are another matter."),
              (Caffeine, CAFFEINE_TAPER),
              (Grapefruit, "Grapefruit and pomelo interfere with many heart-rhythm drugs (amiodarone, dronedarone, some calcium-channel blockers): check with your pharmacist."),
              (Licorice, "Real licorice (glycyrrhizin) drains potassium; low potassium makes arrhythmias more likely."),
          ]),
        c("hypertension", "High blood pressure / low sodium", "Heart & circulation",
          "Sodium raises blood pressure (aim for under 1,500–2,300 mg a day), as do alcohol and real licorice; potassium from fruit and vegetables lowers it.",
          vec![
              harm(Sodium, 8.0, 700.0, "sodium").above(300.0),
              harm(Alcohol, 5.0, 20.0, "alcohol"),
              harm(Licorice, 7.0, 1.0, "real licorice"),
              harm(Caffeine, 2.0, 200.0, "caffeine").above(200.0),
              harm(Added, 2.0, 30.0, "added sugar"),
              harm(Stimulant, 6.0, 1.0, "stimulants"),
              good(Potassium, 1.5, 800.0, "potassium"),
          ],
          vec![(Grapefruit, "Grapefruit interferes with some blood-pressure drugs (felodipine, nifedipine): check with your pharmacist.")]),

        // ------------------------------------------------ headaches & histamine
        c("headache", "MSG, tyramine & histamine (headaches)", "Headaches & histamine",
          "Common food triggers of headaches and migraines: free glutamate (MSG and its hidden forms — yeast extract, hydrolysed protein, broth, soy and fish sauce, Parmesan), tyramine (aged cheese, cured meats, fermented soy, tap beer, overripe fruit), histamine (wine, aged and fermented foods, leftovers, canned fish), nitrites (cured meats), aspartame, sulfites and alcohol.",
          vec![
              harm(Glutamate, 7.0, 600.0, "free glutamate (MSG and its hidden forms)"),
              harm(GluAdded, 3.0, 1.0, "added glutamate (MSG, yeast extract, hydrolysed protein)").floor(4.0, 0.5),
              harm(Nucleotide, 4.0, 1.0, "flavour enhancers (inosinate, guanylate) that amplify glutamate"),
              harm(Tyramine, 8.0, 6.0, "tyramine"),
              harm(Histamine, 7.0, 1.0, "histamine"),
              harm(Liberator, 4.0, 1.0, "histamine liberators"),
              harm(Dao, 3.0, 1.0, "things that block DAO (the enzyme that clears histamine)"),
              harm(Nitrite, 7.0, 1.0, "nitrites (cured meats)"),
              harm(Aspartame, 5.0, 100.0, "aspartame"),
              harm(Alcohol, 6.0, 14.0, "alcohol"),
              harm(Sulfite, 4.0, 1.0, "sulfites"),
              harm(Cocoa, 3.0, 1.0, "chocolate"),
              harm(Caffeine, 3.0, 200.0, "a lot of caffeine").above(250.0),
          ],
          vec![
              (Caffeine, "Caffeine relieves some headaches, but if you have it daily, missing your usual amount brings withdrawal headaches 12–24 hours later."),
              (Histamine, "Histamine builds up as food ages: leftovers, slow-cooked broths and fish that isn't very fresh carry more. Freeze leftovers rather than keeping them in the fridge."),
          ]),
        c("histamine", "Histamine intolerance / MCAS", "Headaches & histamine",
          "Histamine intolerance (low DAO enzyme) and mast cell activation: limits histamine-rich foods (fermented and aged foods, alcohol, vinegar, canned and smoked fish, cured meats, spinach, tomato, eggplant, avocado), histamine liberators (citrus, strawberries, pineapple, chocolate, nuts, egg white, some additives) and things that block DAO (alcohol, black and green tea, energy drinks).",
          vec![
              harm(Histamine, 9.0, 0.8, "histamine"),
              harm(Liberator, 6.0, 1.0, "histamine liberators"),
              harm(Dao, 6.0, 1.0, "DAO blockers"),
              harm(Alcohol, 6.0, 10.0, "alcohol (releases histamine and blocks DAO)"),
              harm(Tyramine, 3.0, 10.0, "other biogenic amines (tyramine)"),
              harm(Sulfite, 3.0, 1.0, "sulfites"),
              harm(Nitrite, 2.0, 1.0, "nitrites"),
          ],
          vec![(Histamine, "Histamine builds up as food ages: eat food freshly cooked, and freeze leftovers rather than keeping them in the fridge.")]),

        // ------------------------------------------------------ skin & sinuses
        // Cold sores: herpes simplex needs arginine to replicate and lysine
        // competes with it (Griffith et al., Dermatologica 1987; Mailoo &
        // Rampes, Integr Med 2017, a review that finds lysine helps at 3 g+
        // a day and the diet itself unproven). What counts is arginine
        // beyond the meal's lysine: a handful of almonds has about 690 mg
        // arginine to 160 mg lysine, a cup of milk 290 mg to 640 mg.
        c("cold_sores", "Cold sores (HSV-1)", "Skin & sinuses",
          "Cold sores come from the herpes simplex virus, which needs the amino acid arginine to multiply; lysine competes with it. Some people find outbreaks follow foods with much more arginine than lysine (nuts, peanuts, seeds, gelatin and collagen, and to a lesser degree oats and wheat) and do better with lysine-rich ones (dairy, fish, meat, eggs, beans). The evidence is modest: lysine supplements helped in some trials, but avoiding arginine hasn't been properly tested. Sun, stress, illness, fatigue and lip injury are better-established triggers. During an outbreak, acidic and spicy foods sting.",
          vec![
              harm(ArgExcess, 7.0, 400.0, "arginine (more than the lysine with it)").above(100.0),
              harm(Acidic, 1.5, 1.0, "acidic foods (sting an open sore)"),
              harm(Capsaicin, 1.0, 1.0, "chilli heat (stings an open sore)"),
          ],
          vec![
              (ArgExcess, "Having lysine-rich foods in the same meal (cheese, yogurt, milk, fish) balances the arginine in nuts and seeds."),
              (Cocoa, "Chocolate is on most cold-sore lists, but its protein carries arginine and lysine in similar amounts, and a bar has only a few grams of protein: nuts and seeds carry far more arginine."),
          ]),
        // Sinusitis: alcohol congests the nose (nasal reactions in about
        // three-quarters of people with AERD: Cardet et al., J Allergy Clin
        // Immunol Pract 2014); a low-salicylate diet improved symptoms in
        // AERD (Sommer et al., Int Forum Allergy Rhinol 2016); dairy doesn't
        // increase mucus (Pinnock et al. 1990; Wüthrich et al. 2005).
        c("sinusitis", "Sinusitis & nasal polyps", "Skin & sinuses",
          "For chronic sinusitis, nasal polyps and a constantly stuffy nose. Alcohol swells the lining of the nose in many people, and histamine-rich and sulfite-preserved foods (wine, beer, aged and fermented foods) can block it up. With aspirin-exacerbated respiratory disease (AERD or Samter's triad: polyps, asthma and a reaction to aspirin and ibuprofen), most people react to alcohol, and a low-salicylate diet (fewer spices, berries, dried fruit, mint, honey, tea and wine) eased symptoms in a small trial. Fluids keep mucus thin. Despite its reputation, dairy doesn't make more mucus.",
          vec![
              harm(Alcohol, 7.0, 14.0, "alcohol (swells the nasal lining)"),
              harm(Histamine, 3.5, 1.0, "histamine"),
              harm(Liberator, 1.5, 1.0, "histamine liberators"),
              harm(Sulfite, 3.0, 1.0, "sulfites"),
              harm(Salicylate, 4.0, 3.0, "salicylates (for aspirin-sensitive sinus disease, AERD)"),
              good(Fluid, 1.0, 500.0, "fluids (keep mucus thin)"),
          ],
          vec![
              (Salicylate, "Salicylates matter mainly with AERD (asthma and polyps with a reaction to aspirin or ibuprofen). Without it they aren't a known sinus trigger, so if aspirin and ibuprofen don't bother you, this part of the score matters less."),
              (Alcohol, "In AERD about three in four people get a stuffy nose or wheeze after alcohol, often after small amounts, and most often with wine and beer."),
              (Dairy, "Milk can feel as if it coats the throat, but studies find it doesn't increase mucus or congestion."),
              (Capsaicin, "Chilli makes the nose run for a while, which can feel like it clears the sinuses. It doesn't harm them."),
          ]),

        // ------------------------------------------------ metabolism & hormones
        c("blood_sugar", "Blood sugar (hyper & hypoglycemia)", "Metabolism & hormones",
          "For diabetes, prediabetes and reactive hypoglycemia: fast carbohydrates (sugar, sweet drinks, white bread, rice, potatoes) spike blood sugar, and with reactive hypoglycemia a spike is followed by a crash 2–4 hours later. Protein, fat and fibre in the meal slow it down; alcohol can drop blood sugar for hours.",
          vec![
              harm(Gl, 8.0, 20.0, "a high glycemic load"),
              harm(Added, 5.0, 25.0, "added sugar"),
              harm(Alcohol, 5.0, 20.0, "alcohol (can drop blood sugar for hours)"),
              good(Fiber, 1.0, 8.0, "fibre"),
          ],
          vec![(Alcohol, "Alcohol stops the liver releasing glucose, so blood sugar can fall hours later — especially on an empty stomach, or with insulin or sulfonylureas. Eat with it.")]),
        c("thyroid", "Thyroid (hypothyroid / Hashimoto's)", "Metabolism & hormones",
          "For an underactive thyroid and Hashimoto's: goitrogens (raw cruciferous vegetables in large amounts, soy, millet, cassava) matter mostly when iodine is low; too much iodine (kelp, kombu) can worsen Hashimoto's. Soy, coffee, calcium, iron and fibre get in the way of levothyroxine. Many with Hashimoto's do better without gluten (it shares genes with coeliac disease). Selenium helps (Brazil nuts).",
          vec![
              harm(Goitrogen, 4.0, 2.0, "goitrogens (raw crucifers, soy, millet)"),
              harm(Soy, 4.0, 1.0, "soy (slows levothyroxine absorption)"),
              harm(Iodine, 6.0, 300.0, "too much iodine").above(300.0),
              harm(Gluten, 3.0, 100.0, "gluten (linked with Hashimoto's)"),
              good(Selenium, 1.0, 55.0, "selenium"),
          ],
          vec![
              (Coffee, "Take levothyroxine with water 30–60 minutes before coffee: coffee can cut its absorption by up to a third."),
              (Soy, "Soy can reduce levothyroxine absorption: keep your soy intake steady and take the tablet 4 hours apart."),
              (Dairy, "Calcium (dairy, supplements) binds levothyroxine: keep them 4 hours apart from your tablet."),
              (Iodine, "Seaweeds like kelp and kombu can carry many times the daily iodine limit, which can flare Hashimoto's."),
          ]),
        c("hyperthyroid", "Overactive thyroid (Graves')", "Metabolism & hormones",
          "For hyperthyroidism and Graves' disease: iodine feeds thyroid hormone production (seaweed, kelp, iodized salt, dairy, shellfish), and caffeine and stimulants add to the racing heart and tremor.",
          vec![
              harm(Iodine, 8.0, 200.0, "iodine").above(150.0),
              harm(Caffeine, 4.0, 150.0, "caffeine (adds to palpitations and tremor)").above(100.0),
              harm(Stimulant, 6.0, 1.0, "stimulants"),
          ],
          vec![(Iodine, "Before radioactive iodine treatment, a strict low-iodine diet is usually needed: follow your clinic's list.")]),
        c("gout", "Gout (low purine)", "Metabolism & hormones",
          "Purines become uric acid: organ meats, anchovies, sardines, shellfish and red meat are highest. Beer is the worst drink (alcohol plus yeast purines), then spirits; sugary drinks sweetened with fructose raise uric acid too. Coffee and low-fat dairy are linked with fewer attacks.",
          vec![
              harm(Purine, 8.0, 200.0, "purines").above(100.0),
              harm(Alcohol, 7.0, 14.0, "alcohol"),
              harm(Fructose, 4.0, 5.0, "fructose (sweet drinks, HFCS)"),
              harm(Added, 3.0, 30.0, "added sugar"),
              good(Coffee, 0.7, 1.0, "coffee (linked with lower uric acid)"),
              good(Fluid, 0.5, 500.0, "fluids"),
          ],
          vec![]),
        c("low_oxalate", "Low oxalate (kidney stones)", "Metabolism & hormones",
          "Most kidney stones are calcium oxalate. A low-oxalate diet (usually under 50–100 mg a day) limits spinach, chard, rhubarb, beets, almonds and cashews, potatoes with skin, dark chocolate and cocoa, black tea, buckwheat and bran. Eating calcium with oxalate-rich foods binds it in the gut.",
          vec![harm(Oxalate, 9.0, 60.0, "oxalate").above(10.0)],
          vec![(Oxalate, "Have a calcium food (dairy, calcium-set tofu) in the same meal: calcium binds oxalate in the gut before it's absorbed.")]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_groups_known() {
        let mut ids: Vec<_> = all().iter().map(|c| c.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n);
        for c in all() {
            assert!(GROUPS.contains(&c.group), "{}", c.group);
            assert!(!c.rules.is_empty());
        }
    }

    #[test]
    fn the_requested_conditions_are_all_here() {
        for id in [
            "vegan", "vegetarian", "dairy_free", "gluten_free", "sibo", "h2s_sibo", "low_fodmap", "dysautonomia",
            "arrhythmia", "headache", "sucrose", "blood_sugar", "thyroid", "cold_sores", "sinusitis",
        ] {
            assert!(by_id(id).is_some(), "{id}");
        }
    }
}
