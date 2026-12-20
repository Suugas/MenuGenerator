use crate::fonctions::get_saison;
use chrono::{DateTime, Datelike, Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fmt::format,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategorieTag {
    Ingredients,
    Ustensile,
    Evenement,
    TypePlat,
    RegimePreparation,
}
impl CategorieTag {
    /// Ordre d'affichage des catégories dans les menus de sélection de tags
    pub const TOUS: [CategorieTag; 5] = [
        CategorieTag::Ingredients,
        CategorieTag::Ustensile,
        CategorieTag::Evenement,
        CategorieTag::TypePlat,
        CategorieTag::RegimePreparation,
    ];

    /// Nom affiché dans l'interface
    pub fn nom(&self) -> &'static str {
        match self {
            CategorieTag::Ingredients => "Ingrédients",
            CategorieTag::Ustensile => "Ustensile",
            CategorieTag::Evenement => "Évènement",
            CategorieTag::TypePlat => "Type de plat",
            CategorieTag::RegimePreparation => "Régime & préparation",
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    Viande,
    Boeuf,
    Porc,
    Poulet,
    Poisson,
    Vegetarien,
    Halal,
    Pates,
    Riz,
    Patates,
    Legumes,
    Oeufs,
    Fromage,
    Rapide,
    Mijote,
    PetitDej,
    Gouter,
    Dessert,
    Entree,
    Veau,
    Agneau,
    Canard,
    Gibier,
    Lapin,
    Abats,
    Soupe,
    Crustaces,
    Salade,
    Tarte,
    Friteuse,
    Four,
    Vapeur,
    Gril,
    SansCuisson,
    Plat,
    Volaille,
    Dinde,
    FetesAutomnales,
    FetesHivernales,
    Paques,
    FetesEstivales,
    SaintValentin,
    Chandeleur,
    MardiGras,
    Epiphanie,
}
impl Tag {
    /// Tous les tags, dans l'ordre d'affichage (à compléter si tu ajoutes une variante)
    pub const TOUS: [Tag; 45] = [
        Tag::Viande,
        Tag::Boeuf,
        Tag::Porc,
        Tag::Poulet,
        Tag::Poisson,
        Tag::Vegetarien,
        Tag::Halal,
        Tag::Pates,
        Tag::Riz,
        Tag::Patates,
        Tag::Legumes,
        Tag::Oeufs,
        Tag::Fromage,
        Tag::Rapide,
        Tag::Mijote,
        Tag::PetitDej,
        Tag::Gouter,
        Tag::Dessert,
        Tag::Entree,
        Tag::Veau,
        Tag::Agneau,
        Tag::Canard,
        Tag::Gibier,
        Tag::Lapin,
        Tag::Abats,
        Tag::Soupe,
        Tag::Crustaces,
        Tag::Salade,
        Tag::Tarte,
        Tag::Friteuse,
        Tag::Four,
        Tag::Vapeur,
        Tag::Gril,
        Tag::SansCuisson,
        Tag::Plat,
        Tag::Volaille,
        Tag::Dinde,
        Tag::FetesAutomnales,
        Tag::FetesHivernales,
        Tag::Paques,
        Tag::FetesEstivales,
        Tag::SaintValentin,
        Tag::Chandeleur,
        Tag::MardiGras,
        Tag::Epiphanie,
    ];

    /// Catégorie (thème) du tag pour le regroupement dans les menus de sélection
    pub fn categorie(&self) -> CategorieTag {
        match self {
            Tag::Viande
            | Tag::Boeuf
            | Tag::Porc
            | Tag::Poulet
            | Tag::Volaille
            | Tag::Dinde
            | Tag::Veau
            | Tag::Agneau
            | Tag::Canard
            | Tag::Gibier
            | Tag::Lapin
            | Tag::Abats
            | Tag::Poisson
            | Tag::Crustaces
            | Tag::Pates
            | Tag::Riz
            | Tag::Patates
            | Tag::Legumes
            | Tag::Oeufs
            | Tag::Fromage => CategorieTag::Ingredients,

            Tag::Friteuse | Tag::Four | Tag::Vapeur | Tag::Gril | Tag::SansCuisson => {
                CategorieTag::Ustensile
            }

            Tag::FetesAutomnales
            | Tag::FetesHivernales
            | Tag::FetesEstivales
            | Tag::Paques
            | Tag::SaintValentin
            | Tag::Chandeleur
            | Tag::MardiGras
            | Tag::Epiphanie => CategorieTag::Evenement,

            Tag::PetitDej
            | Tag::Gouter
            | Tag::Entree
            | Tag::Plat
            | Tag::Dessert
            | Tag::Soupe
            | Tag::Salade
            | Tag::Tarte => CategorieTag::TypePlat,

            Tag::Vegetarien | Tag::Halal | Tag::Rapide | Tag::Mijote => {
                CategorieTag::RegimePreparation
            }
        }
    }

    /// Nom affiché dans l'interface
    pub fn nom(&self) -> &'static str {
        match self {
            Tag::Viande => "Viande",
            Tag::Boeuf => "Boeuf",
            Tag::Porc => "Porc",
            Tag::Poulet => "Poulet",
            Tag::Poisson => "Poisson",
            Tag::Vegetarien => "Végétarien",
            Tag::Halal => "Halal",
            Tag::Pates => "Pâtes",
            Tag::Riz => "Riz",
            Tag::Patates => "Patates",
            Tag::Legumes => "Légumes",
            Tag::Oeufs => "Œufs",
            Tag::Fromage => "Fromage",
            Tag::Rapide => "Rapide",
            Tag::Mijote => "Mijoté",
            Tag::PetitDej => "Petit-déj",
            Tag::Gouter => "Goûter",
            Tag::Dessert => "Dessert",
            Tag::Entree => "Entrée",
            Tag::Veau => "Veau",
            Tag::Agneau => "Agneau",
            Tag::Canard => "Canard",
            Tag::Gibier => "Gibier",
            Tag::Lapin => "Lapin",
            Tag::Abats => "Abats",
            Tag::Soupe => "Soupe",
            Tag::Crustaces => "Crustacés",
            Tag::Salade => "Salade",
            Tag::Tarte => "Tarte",
            Tag::Friteuse => "Friteuse",
            Tag::Four => "Four",
            Tag::Vapeur => "Vapeur",
            Tag::Gril => "Gril",
            Tag::SansCuisson => "Sans cuisson",
            Tag::Plat => "Plat",
            Tag::Volaille => "Volaille",
            Tag::Dinde => "Dinde",
            Tag::FetesAutomnales => "Fetes Automnales",
            Tag::FetesHivernales => "Fetes Hivernales",
            Tag::Paques => "Paques",
            Tag::FetesEstivales => "Fetes Estivales",
            Tag::SaintValentin => "Saint Valentin",
            Tag::Chandeleur => "Chandeleur",
            Tag::MardiGras => "Mardi Gras",
            Tag::Epiphanie => "Epiphanie",
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Hash)]
pub enum Saison {
    Automne,
    Hiver,
    Printemps,
    Ete,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Ingredient {
    pub nom: String,
    pub disponibilité: HashSet<Saison>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ElementIngredient {
    pub ingredient: Ingredient,
    pub quantite: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ListIngredient {
    pub ingredients: HashMap<String, ElementIngredient>,
}
impl ListIngredient {
    pub fn new() -> Self {
        ListIngredient {
            ingredients: HashMap::new(),
        }
    }

    pub fn display(&self) -> String {
        let mut res: String = String::from("");
        for (nom, element) in &self.ingredients {
            res.push_str(&format!("{}: {} - ", nom, element.quantite));
        }
        res
    }

    /// Ajoute `nb` unités de `ingredient` (cumule si déjà présent, clé = nom)
    pub fn add(&mut self, ingredient: Ingredient, nb: i32) {
        if let Some(element) = self.ingredients.get_mut(&ingredient.nom) {
            element.quantite += nb;
        } else {
            self.ingredients.insert(
                ingredient.nom.clone(),
                ElementIngredient {
                    ingredient,
                    quantite: nb,
                },
            );
        }
    }

    pub fn add_list(&mut self, liste: &ListIngredient) {
        for element in liste.ingredients.values() {
            self.add(element.ingredient.clone(), element.quantite);
        }
    }

    pub fn reduce(&mut self, name: String, nb: i32) {
        if let Some(element) = self.ingredients.get_mut(&name) {
            element.quantite -= nb;
        }
    }

    pub fn remove(&mut self, name: String) {
        self.ingredients.remove(&name);
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Recette {
    pub name: String,
    pub nbPersonne: i32,
    pub duree: i32,
    pub ingredients: ListIngredient,
    pub recette: String,
    pub activable: bool,
    #[serde(default)]
    pub est_reste: bool,
    #[serde(default)]
    pub tags: Vec<Tag>,
}
impl Recette {
    pub fn display(&self) -> String {
        return format!(
            "{} pour {} personnes ({}):\n{}",
            &self.name,
            &self.nbPersonne,
            &self.duree,
            &self.ingredients.display(),
        );
    }
    pub fn affichage_complet(&self) -> String {
        return format!(
            "{} pour {} personnes ({}):\n{}\n{}",
            &self.name,
            &self.nbPersonne,
            &self.duree,
            &self.ingredients.display(),
            &self.recette
        );
    }
    pub fn multNbRecette(&mut self, nb: i32) {
        for element in self.ingredients.ingredients.values_mut() {
            element.quantite *= nb;
        }
        self.nbPersonne *= nb;
    }

    pub fn is_valable(&self) -> bool {
        // La saison est calculée une seule fois, et la liste d'ingrédients n'est plus clonée
        let saison = get_saison(&Local::now());
        self.ingredients.ingredients.values().all(|ing| {
            ing.ingredient.disponibilité.is_empty()
                || ing.ingredient.disponibilité.contains(&saison)
        })
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Repas {
    pub name: String,
    pub nbPersonne: i32,
    pub recette: Option<Recette>,
    /// Entrée du repas (recette taguée « Entrée »), si le repas en comporte une
    #[serde(default)]
    pub entree: Option<Recette>,
    /// Dessert du repas (recette taguée « Dessert »), si le repas en comporte un
    #[serde(default)]
    pub dessert: Option<Recette>,
}
impl Repas {
    pub fn new(name: &str, nb_personne: i32) -> Self {
        Repas {
            name: name.to_string(),
            nbPersonne: nb_personne,
            recette: None,
            entree: None,
            dessert: None,
        }
    }

    pub fn display(&self) -> String {
        let recette_txt = match &self.recette {
            Some(r) => format!("{} : {}", r.name, r.ingredients.display()),
            None => "Aucune".to_string(),
        };
        return format!(
            "Name: {} - Nb de personne: {} - recette: {}",
            self.name, self.nbPersonne, recette_txt,
        );
    }
}
