use chrono::{DateTime, Local, Timelike};
use eframe::egui;
use eframe::egui::{Color32, RichText, Stroke};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::fonctions::{
    Config, Partie, add_value, creer_liste_courses, generateMenu, getSumDuration,
    mettre_a_jour_semaines, regenerer_repas, sauvegarder_recettes, saveWeeks,
};
use crate::menu::{CategorieTag, Ingredient, ListIngredient, Recette, Saison, Tag};
use crate::schedule::{Day, Week};

// =====================================================================
//  PALETTE
// =====================================================================
pub const BG: Color32 = Color32::from_rgb(21, 23, 28);
pub const PANEL: Color32 = Color32::from_rgb(29, 32, 39);
pub const CARD: Color32 = Color32::from_rgb(39, 43, 53);
pub const CARD_HOVER: Color32 = Color32::from_rgb(54, 59, 72);
pub const ACCENT: Color32 = Color32::from_rgb(255, 170, 64);
pub const SUR_ACCENT: Color32 = Color32::from_rgb(40, 24, 4); // texte sur fond orange
pub const OK: Color32 = Color32::from_rgb(88, 196, 130);
pub const SUR_OK: Color32 = Color32::from_rgb(10, 40, 25); // texte sur fond vert
pub const KO: Color32 = Color32::from_rgb(226, 98, 98);
pub const TEXTE: Color32 = Color32::from_rgb(232, 235, 240);
pub const TEXTE_DISCRET: Color32 = Color32::from_rgb(200, 206, 218);

const REPAS_NOMS: [&str; 4] = ["Petit-déj", "Déjeuner", "Goûter", "Dîner"];
const REPAS_COULEURS: [Color32; 4] = [
    Color32::from_rgb(255, 196, 92),  // petit-déj
    Color32::from_rgb(120, 200, 140), // déjeuner
    Color32::from_rgb(240, 140, 170), // goûter
    Color32::from_rgb(130, 160, 245), // dîner
];

/// Mélange une couleur avec du blanc (t = 0.0 : inchangée, 1.0 : blanc)
fn eclaircir(c: Color32, t: f32) -> Color32 {
    let m = |v: u8| (v as f32 + (255.0 - v as f32) * t).round() as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

/// A appeler une seule fois au démarrage : applique les couleurs, arrondis et tailles de texte.
pub fn appliquer_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(15, 17, 21);
    v.faint_bg_color = Color32::from_rgb(34, 37, 45);
    v.window_rounding = egui::Rounding::same(12.0);

    let arrondi = egui::Rounding::same(8.0);

    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(52, 56, 68));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXTE);
    v.widgets.noninteractive.rounding = arrondi;

    v.widgets.inactive.bg_fill = CARD;
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(58, 63, 77));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXTE);
    v.widgets.inactive.rounding = arrondi;

    v.widgets.hovered.bg_fill = CARD_HOVER;
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.hovered.rounding = arrondi;

    // ATTENTION : egui utilise aussi fg_stroke de "active" comme couleur de tous les
    // textes .strong(). Il doit donc rester clair (sinon les titres deviennent sombres).
    v.widgets.active.bg_fill = Color32::from_rgb(190, 120, 35);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(190, 120, 35);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.active.rounding = arrondi;

    v.widgets.open.rounding = arrondi;

    v.selection.bg_fill = ACCENT.linear_multiply(0.30);
    v.selection.stroke = Stroke::new(1.0, eclaircir(ACCENT, 0.55));

    style.visuals = v;

    use egui::{FontFamily, FontId, TextStyle};
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(24.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(15.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(14.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.0, FontFamily::Proportional),
    );

    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 26.0;

    ctx.set_style(style);
}

/// Cadre des barres du haut / du bas
pub fn cadre_barre() -> egui::Frame {
    egui::Frame::none()
        .fill(PANEL)
        .inner_margin(egui::Margin::symmetric(16.0, 9.0))
}

/// Cadre de la zone centrale
pub fn cadre_central() -> egui::Frame {
    egui::Frame::none()
        .fill(BG)
        .inner_margin(egui::Margin::symmetric(20.0, 10.0))
}

// =====================================================================
//  PETITS COMPOSANTS
// =====================================================================

/// Carte à coins arrondis (fond de couleur + marge intérieure)
fn carte(fond: Color32) -> egui::Frame {
    egui::Frame::none()
        .fill(fond)
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(12.0))
}

/// Petite pastille d'information ("4 personnes", "25 min", ...)
fn pastille(ui: &mut egui::Ui, texte: &str, couleur: Color32) {
    egui::Frame::none()
        .fill(couleur.linear_multiply(0.22))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(texte)
                    .size(12.5)
                    .color(eclaircir(couleur, 0.5)),
            );
        });
}

/// Interrupteur ON / OFF. Retourne true si la valeur a changé.
fn interrupteur(ui: &mut egui::Ui, actif: &mut bool) -> bool {
    let (texte, fond, couleur_texte) = if *actif {
        ("ON", OK, SUR_OK)
    } else {
        ("OFF", Color32::from_rgb(70, 74, 86), TEXTE_DISCRET)
    };
    let reponse = ui.add_sized(
        [46.0, 24.0],
        egui::Button::new(RichText::new(texte).strong().color(couleur_texte)).fill(fond),
    );
    if reponse.clicked() {
        *actif = !*actif;
        return true;
    }
    false
}

/// Pastille avec une petite croix. Retourne true si la croix a été cliquée.
fn puce_supprimable(ui: &mut egui::Ui, texte: &str, couleur: Color32) -> bool {
    let mut supprimer = false;
    egui::Frame::none()
        .fill(couleur.linear_multiply(0.22))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(8.0, 1.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    RichText::new(texte)
                        .size(12.5)
                        .color(eclaircir(couleur, 0.5)),
                );
                let croix =
                    egui::Button::new(RichText::new("×").size(15.0).color(eclaircir(couleur, 0.5)))
                        .frame(false);
                if ui.add(croix).on_hover_text("Retirer").clicked() {
                    supprimer = true;
                }
            });
        });
    supprimer
}

/// Titre d'une section dans une carte
fn titre_section(ui: &mut egui::Ui, texte: &str) {
    ui.label(RichText::new(texte).size(17.0).strong().color(ACCENT));
    ui.add_space(4.0);
}

const SAISONS: [(Saison, &str); 4] = [
    (Saison::Printemps, "Print."),
    (Saison::Ete, "Été"),
    (Saison::Automne, "Aut."),
    (Saison::Hiver, "Hiver"),
];

/// Boutons de choix des saisons d'un ingrédient (aucune sélection = toute l'année)
fn choix_saisons(ui: &mut egui::Ui, saisons: &mut HashSet<Saison>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for (saison, nom) in SAISONS.iter() {
            let actif = saisons.contains(saison);
            if ui.selectable_label(actif, *nom).clicked() {
                if actif {
                    saisons.remove(saison);
                } else {
                    saisons.insert(saison.clone());
                }
            }
        }
    });
}

/// Bouton de recette coloré (grille de la semaine, aperçu...)
fn bouton_recette(
    ui: &mut egui::Ui,
    texte: &str,
    couleur: Color32,
    largeur: f32,
    hauteur: f32,
    taille: f32,
    survol: String,
) -> egui::Response {
    let bouton = egui::Button::new(RichText::new(texte).size(taille).color(Color32::WHITE))
        .fill(couleur.linear_multiply(0.16))
        .stroke(Stroke::new(1.0, couleur.linear_multiply(0.5)));
    ui.add_sized([largeur, hauteur], bouton)
        .on_hover_text(survol)
}

/// Une ligne de l'aperçu : [nom de la recette] [🔄]. Retourne true si « recharger » a été cliqué.
fn ligne_apercu(
    ui: &mut egui::Ui,
    prefixe: &str,
    rec: Option<&Recette>,
    couleur: Color32,
    largeur: f32,
    survol_reload: &str,
) -> bool {
    let mut recharge = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let largeur_nom = largeur - 30.0;
        let max_car = ((largeur_nom - 14.0) / 6.2).max(6.0) as usize;
        match rec {
            Some(r) => {
                let mut nom = r.name.clone();
                if r.est_reste {
                    nom = format!("(reste) {}", nom);
                }
                let texte = if prefixe.is_empty() {
                    tronquer(&nom, max_car)
                } else {
                    tronquer(&format!("{} · {}", prefixe, nom), max_car)
                };
                bouton_recette(
                    ui,
                    &texte,
                    couleur,
                    largeur_nom,
                    24.0,
                    12.0,
                    format!("{} - {} min", r.name, r.duree),
                );
            }
            None => {
                ui.add_sized(
                    [largeur_nom, 24.0],
                    egui::Label::new(RichText::new("—").color(TEXTE_DISCRET)),
                );
            }
        }
        if ui
            .add_sized([26.0, 24.0], egui::Button::new("🔄"))
            .on_hover_text(survol_reload)
            .clicked()
        {
            recharge = true;
        }
    });
    recharge
}

// =====================================================================
//  OUTILS DE FORMATAGE (dates en français, ingrédients, étapes)
// =====================================================================
const JOURS: [&str; 7] = [
    "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche",
];
const JOURS_COURTS: [&str; 7] = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];
const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const MOIS_COURTS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];

fn nombre(date: &DateTime<Local>, format: &str) -> usize {
    date.format(format)
        .to_string()
        .parse::<usize>()
        .unwrap_or(1)
}

fn index_jour(date: &DateTime<Local>) -> usize {
    nombre(date, "%u").saturating_sub(1).min(6) // %u : lundi = 1 ... dimanche = 7
}

fn index_mois(date: &DateTime<Local>) -> usize {
    nombre(date, "%m").saturating_sub(1).min(11)
}

fn jour_court(date: &DateTime<Local>) -> &'static str {
    JOURS_COURTS[index_jour(date)]
}

fn date_longue(date: &DateTime<Local>) -> String {
    format!(
        "{} {} {} {}",
        JOURS[index_jour(date)],
        nombre(date, "%d"),
        MOIS[index_mois(date)],
        date.format("%Y")
    )
}

fn date_courte(date: &DateTime<Local>) -> String {
    format!("{} {}", nombre(date, "%d"), MOIS_COURTS[index_mois(date)])
}

fn est_aujourdhui(date: &DateTime<Local>) -> bool {
    date.format("%Y-%m-%d").to_string() == Local::now().format("%Y-%m-%d").to_string()
}

/// "Pâtes (g)" -> ("Pâtes", "g")
fn nom_et_unite(nom: &str) -> (String, String) {
    let nom = nom.trim();
    if nom.ends_with(')') {
        if let Some(pos) = nom.rfind(" (") {
            let base = nom[..pos].trim().to_string();
            let unite = nom[pos + 2..nom.len() - 1].trim().to_string();
            return (base, unite);
        }
    }
    (nom.to_string(), String::new())
}

/// Ingrédients triés par nom : (nom, "200 g")
fn ingredients_tries(liste: &ListIngredient) -> Vec<(String, String)> {
    let mut v: Vec<(String, i32)> = liste
        .ingredients
        .iter()
        .map(|(nom, element)| (nom.clone(), element.quantite))
        .collect();
    v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

    v.into_iter()
        .map(|(nom, quantite)| {
            let (base, unite) = nom_et_unite(&nom);
            let texte = if unite.is_empty() {
                format!("{}", quantite)
            } else {
                format!("{} {}", quantite, unite)
            };
            (base, texte)
        })
        .collect()
}

/// "1 personne" / "3 personnes"
fn personnes(n: i32) -> String {
    if n > 1 {
        format!("{} personnes", n)
    } else {
        format!("{} personne", n)
    }
}

/// Minuscules, sans accents : "Pâtes" et "pates" se retrouvent
fn normaliser(texte: &str) -> String {
    texte
        .to_lowercase()
        .replace('œ', "oe")
        .replace('æ', "ae")
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

/// La recette correspond-elle à la recherche ? Chaque mot doit se trouver dans le nom,
/// un ingrédient ou un tag (sans tenir compte des majuscules ni des accents).
fn correspond_recherche(rec: &Recette, mots: &[String]) -> bool {
    if mots.is_empty() {
        return true;
    }
    let mut texte = normaliser(&rec.name);
    for nom in rec.ingredients.ingredients.keys() {
        texte.push(' ');
        texte.push_str(&normaliser(nom));
    }
    for tag in rec.tags.iter() {
        texte.push(' ');
        texte.push_str(&normaliser(tag.nom()));
    }
    mots.iter().all(|mot| texte.contains(mot.as_str()))
}

// =====================================================================
//  SELECTION DE TAGS (recherche + regroupement par catégorie)
// =====================================================================

/// Barre de recherche affichée en haut d'un menu de sélection de tags.
/// Retourne les mots recherchés en minuscules sans accents.
fn barre_recherche_tags(ui: &mut egui::Ui, texte: &mut String, largeur: f32) -> Vec<String> {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let larg_champ = if texte.is_empty() {
            largeur
        } else {
            (largeur - 26.0).max(80.0)
        };
        ui.add(
            egui::TextEdit::singleline(texte)
                .hint_text("Rechercher un tag...")
                .desired_width(larg_champ),
        );
        if !texte.is_empty()
            && ui
                .add_sized([22.0, 22.0], egui::Button::new("×"))
                .on_hover_text("Effacer")
                .clicked()
        {
            texte.clear();
        }
    });
    normaliser(texte)
        .split_whitespace()
        .map(|m| m.to_string())
        .collect()
}

/// Indique si le nom du tag contient tous les mots recherchés (sans majuscules ni accents).
fn tag_correspond(tag: Tag, mots: &[String]) -> bool {
    if mots.is_empty() {
        return true;
    }
    let nom = normaliser(tag.nom());
    mots.iter().all(|m| nom.contains(m.as_str()))
}

/// Regroupe les tags donnés selon `CategorieTag::TOUS` (en ignorant les catégories vides).
fn tags_par_categorie(tags: &[Tag]) -> Vec<(CategorieTag, Vec<Tag>)> {
    CategorieTag::TOUS
        .iter()
        .copied()
        .filter_map(|cat| {
            let liste: Vec<Tag> = tags
                .iter()
                .copied()
                .filter(|t| t.categorie() == cat)
                .collect();
            if liste.is_empty() {
                None
            } else {
                Some((cat, liste))
            }
        })
        .collect()
}

/// Affiche une liste de tags regroupés par thème avec une barre de recherche fixe au-dessus.
/// Pendant une recherche, les catégories contenant des résultats s'ouvrent automatiquement.
fn afficher_liste_tags_coches<F>(
    ui: &mut egui::Ui,
    id_source: &str,
    recherche: &mut String,
    tags_disponibles: &[Tag],
    max_hauteur: f32,
    mut afficher_tag: F,
) where
    F: FnMut(&mut egui::Ui, Tag),
{
    let largeur = 230.0;
    ui.set_min_width(largeur);
    let mots = barre_recherche_tags(ui, recherche, largeur);
    let en_recherche = !mots.is_empty();
    ui.separator();

    let filtres: Vec<Tag> = tags_disponibles
        .iter()
        .copied()
        .filter(|&t| tag_correspond(t, &mots))
        .collect();
    let groupes = tags_par_categorie(&filtres);

    egui::ScrollArea::vertical()
        .id_source(id_source)
        .max_height(max_hauteur)
        .show(ui, |ui| {
            if groupes.is_empty() {
                ui.label(RichText::new("Aucun tag trouvé.").color(TEXTE_DISCRET));
                return;
            }
            for (cat, liste) in groupes {
                let titre = RichText::new(format!("{} ({})", cat.nom(), liste.len()))
                    .strong()
                    .color(ACCENT);
                egui::CollapsingHeader::new(titre)
                    .id_source((id_source, cat.nom()))
                    .default_open(true)
                    .open(if en_recherche { Some(true) } else { None })
                    .show(ui, |ui| {
                        for tag in liste {
                            afficher_tag(ui, tag);
                        }
                    });
            }
        });
}

/// Bouton avec une icône de poubelle dessinée à la main (aucune police d'icônes nécessaire)
fn bouton_poubelle(ui: &mut egui::Ui) -> egui::Response {
    let (rect, reponse) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuels = ui.style().interact(&reponse);
        ui.painter().rect(
            rect,
            visuels.rounding,
            visuels.weak_bg_fill,
            visuels.bg_stroke,
        );

        let couleur = if reponse.hovered() { KO } else { TEXTE_DISCRET };
        let trait_ = Stroke::new(1.6, couleur);
        let c = rect.center();
        let pt = |dx: f32, dy: f32| egui::pos2(c.x + dx, c.y + dy);
        let p = ui.painter();

        // couvercle et poignée
        p.line_segment([pt(-7.0, -5.0), pt(7.0, -5.0)], trait_);
        p.line_segment([pt(-2.5, -5.0), pt(-2.5, -8.0)], trait_);
        p.line_segment([pt(-2.5, -8.0), pt(2.5, -8.0)], trait_);
        p.line_segment([pt(2.5, -8.0), pt(2.5, -5.0)], trait_);
        // corps de la poubelle
        p.line_segment([pt(-5.5, -3.0), pt(-4.5, 8.0)], trait_);
        p.line_segment([pt(-4.5, 8.0), pt(4.5, 8.0)], trait_);
        p.line_segment([pt(4.5, 8.0), pt(5.5, -3.0)], trait_);
        // traits intérieurs
        p.line_segment([pt(-1.5, -1.0), pt(-1.5, 5.5)], trait_);
        p.line_segment([pt(1.5, -1.0), pt(1.5, 5.5)], trait_);
    }
    reponse.on_hover_text("Supprimer la recette")
}

/// Enlève un éventuel numéro de début d'étape ("2. Faire cuire" -> "Faire cuire")
fn retirer_numero(texte: &str) -> &str {
    let sans_chiffres = texte.trim_start_matches(|c: char| c.is_ascii_digit());
    if sans_chiffres.len() < texte.len() {
        if let Some(reste) = sans_chiffres
            .strip_prefix('.')
            .or_else(|| sans_chiffres.strip_prefix(')'))
        {
            // "2. Faire cuire" oui, mais "2.5 L d'eau" non
            if reste.starts_with(|c: char| c.is_whitespace()) {
                return reste.trim_start();
            }
        }
    }
    texte
}

/// Découpe le texte de la recette en étapes.
/// - Si le texte contient des lignes vides : une étape = un bloc séparé par une ligne vide
///   (une étape peut donc s'écrire sur plusieurs lignes).
/// - Sinon (ancien format) : une étape par ligne.
fn etapes(texte: &str) -> Vec<String> {
    let propre = texte.replace("\r\n", "\n");
    let lignes: Vec<&str> = propre.trim().lines().map(|l| l.trim()).collect();

    let separe_par_lignes_vides = lignes.iter().any(|l| l.is_empty());

    let blocs: Vec<String> = if separe_par_lignes_vides {
        let mut blocs: Vec<String> = Vec::new();
        let mut courant: Vec<&str> = Vec::new();
        for ligne in lignes {
            if ligne.is_empty() {
                if !courant.is_empty() {
                    blocs.push(courant.join("\n"));
                    courant.clear();
                }
            } else {
                courant.push(ligne);
            }
        }
        if !courant.is_empty() {
            blocs.push(courant.join("\n"));
        }
        blocs
    } else {
        lignes.into_iter().map(|l| l.to_string()).collect()
    };

    blocs
        .into_iter()
        .map(|bloc| retirer_numero(&bloc).to_string())
        .collect()
}

fn tronquer(texte: &str, max: usize) -> String {
    if texte.chars().count() <= max {
        texte.to_string()
    } else {
        let mut s: String = texte.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

// =====================================================================
//  ETAT DE L'APPLICATION
// =====================================================================
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Acceuil,
    Recette,
    Week,
    Config,
    Recettes,
    Edition,
}

/// Une ligne d'ingrédient dans le formulaire d'édition
#[derive(Clone, Debug)]
pub struct LigneIngredient {
    pub nom: String,
    pub unite: String,
    pub quantite: i32,
    /// Vide = disponible toute l'année
    pub saisons: HashSet<Saison>,
}
impl LigneIngredient {
    fn vide() -> Self {
        LigneIngredient {
            nom: String::new(),
            unite: String::new(),
            quantite: 1,
            saisons: HashSet::new(),
        }
    }
}

/// Contenu du formulaire de création / modification d'une recette
#[derive(Clone, Debug)]
pub struct EtatEdition {
    /// Index dans `MonApp::recettes` (None = nouvelle recette)
    pub index: Option<usize>,
    pub nom: String,
    pub nb_personne: i32,
    pub duree: i32,
    pub tags: Vec<Tag>,
    pub ingredients: Vec<LigneIngredient>,
    pub instructions: String,
    pub recherche_tag: String,
    pub erreur: Option<String>,
}
impl EtatEdition {
    pub fn nouvelle() -> Self {
        EtatEdition {
            index: None,
            nom: String::new(),
            nb_personne: 2,
            duree: 20,
            tags: vec![],
            ingredients: vec![LigneIngredient::vide()],
            instructions: String::new(),
            recherche_tag: String::new(),
            erreur: None,
        }
    }

    pub fn depuis(index: usize, r: &Recette) -> Self {
        let mut lignes: Vec<LigneIngredient> = r
            .ingredients
            .ingredients
            .iter()
            .map(|(cle, element)| {
                let (nom, unite) = nom_et_unite(cle);
                LigneIngredient {
                    nom,
                    unite,
                    quantite: element.quantite,
                    saisons: element.ingredient.disponibilité.clone(),
                }
            })
            .collect();
        lignes.sort_by(|a, b| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()));

        EtatEdition {
            index: Some(index),
            nom: r.name.clone(),
            nb_personne: r.nbPersonne,
            duree: r.duree,
            tags: r.tags.clone(),
            ingredients: lignes,
            instructions: r.recette.replace("\r\n", "\n"),
            recherche_tag: String::new(),
            erreur: None,
        }
    }

    fn valider(&self) -> Result<(), String> {
        if self.nom.trim().is_empty() {
            return Err("Le nom de la recette est obligatoire.".to_string());
        }
        if self.nb_personne < 1 {
            return Err("Le nombre de personnes doit être d'au moins 1.".to_string());
        }
        if self.ingredients.iter().all(|l| l.nom.trim().is_empty()) {
            return Err("Ajoute au moins un ingrédient (avec un nom).".to_string());
        }
        Ok(())
    }

    /// Reconstruit la liste d'ingrédients ("Pâtes" + "g" -> "Pâtes (g)")
    fn liste_ingredients(&self) -> ListIngredient {
        let mut liste = ListIngredient::new();
        for l in &self.ingredients {
            let base = l.nom.trim();
            if base.is_empty() {
                continue;
            }
            let unite = l.unite.trim();
            let nom_complet = if unite.is_empty() {
                base.to_string()
            } else {
                format!("{} ({})", base, unite)
            };
            liste.add(
                Ingredient {
                    nom: nom_complet,
                    disponibilité: l.saisons.clone(),
                },
                l.quantite,
            );
        }
        liste
    }
}

enum ActionEdition {
    Rien,
    Enregistrer,
    Annuler,
}

pub struct MonApp {
    pub config: Config,
    pub recettes: Vec<Recette>,
    pub semaines: Vec<Week>,
    pub button_display_recette: bool,
    pub is_button_pressed: HashMap<String, bool>,
    pub page: Page,
    pub page_precedente: Page,
    pub recette_courante: Option<Recette>,
    pub id_week: usize,
    pub duree_max_config: String,
    /// Envoi manuel des ingrédients en cours (thread d'arrière-plan)
    pub envoi_en_cours: Option<Receiver<Result<String, String>>>,
    /// Dernier message d'envoi : (texte, succès ?)
    pub message_envoi: Option<(String, bool)>,
    pub filtres_tags: HashSet<Tag>,
    pub filtres_tags_exclus: HashSet<Tag>,
    /// Formulaire de création / modification d'une recette (page Edition)
    pub edition: Option<EtatEdition>,
    /// Filtre de la page Recettes : durée de préparation maximale
    pub filtre_duree_actif: bool,
    pub filtre_duree_max: i32,
    /// Hauteur mesurée de chaque carte de recette (sert à n'afficher que celles qui sont à l'écran)
    pub hauteurs_recettes: HashMap<usize, f32>,
    /// Résumé des ingrédients et étapes déjà calculés pour chaque recette (vidé à chaque modification)
    pub cache_recettes: HashMap<usize, (String, Vec<String>)>,
    /// Repas (index du repas, index du jour) dont la fenêtre d'options est ouverte
    pub options_repas: Option<(usize, usize)>,
    /// Semaine générée en attente d'acceptation (affichée dans la barre du bas des Réglages)
    pub apercu: Option<Week>,
    pub message_apercu: Option<String>,
    /// Texte de la barre de recherche de la page Recettes
    pub recherche: String,
    /// Textes de recherche dans les menus déroulants de sélection de tags
    pub recherche_tags_imposes: String,
    pub recherche_tags_exclus_repas: String,
    pub recherche_tags_exclus_global: String,
    pub recherche_tags_filtre: String,
    /// Recette (index) dont la suppression attend une confirmation
    pub suppression_en_attente: Option<usize>,
}

impl MonApp {
    /// Durée max de cuisine saisie dans les réglages (sinon celle de la config)
    fn duree_max(&self) -> i32 {
        self.duree_max_config
            .parse()
            .unwrap_or(self.config.duree_max)
    }

    /// Structure (dates, nombre de mangeurs) de la semaine à générer : la semaine prochaine
    fn base_semaine_prochaine(&self) -> Week {
        if let Some(w) = self.semaines.get(1) {
            w.clone()
        } else {
            let mut w = Week {
                days: vec![],
                tMax: 200,
            };
            w.generate_from_weeks(&self.semaines);
            w
        }
    }

    /// Mini fenêtre d'options d'un repas : entrée, dessert, tags imposés et tags exclus
    fn fenetre_options(&mut self, ctx: &egui::Context, semaine: &Week) {
        // Identifiant de l'animation d'ouverture
        let id_anim = egui::Id::new("anim_fenetre_options");

        let Some((r, d)) = self.options_repas else {
            // Fenêtre fermée : on remet l'animation à zéro pour la prochaine ouverture
            ctx.animate_bool_with_time(id_anim, false, 0.0);
            return;
        };
        let nb_jours = semaine.days.len().max(1);
        let index = Config::indice(r, d, nb_jours);
        if r > 3 || index >= self.config.list_nb_mangeur.len() {
            self.options_repas = None;
            return;
        }
        self.config.normaliser();

        let jour = semaine
            .days
            .get(d)
            .map(|x| JOURS[index_jour(&x.date)])
            .unwrap_or("");
        let titre = format!("{} · {}", jour, REPAS_NOMS[r]);
        let mut ouverte = true;
        let mut fermer = false;

        // Animation : la fenêtre descend du haut de l'écran jusqu'au centre (0 -> 1 en 0,3 s)
        let progression = ctx.animate_bool_with_time(id_anim, true, 0.3);
        let facile = 1.0 - (1.0 - progression).powi(3); // ralentit en fin de course
        let decalage = -(1.0 - facile) * (ctx.screen_rect().height() * 0.5 + 180.0);

        // Fond assombri sur tout l'écran (s'estompe en même temps) ; un clic dessus ferme la fenêtre
        let mut clic_fond = false;
        egui::Area::new(egui::Id::new("fond_fenetre_options"))
            .order(egui::Order::Middle)
            .fixed_pos(egui::Pos2::ZERO)
            .show(ctx, |ui| {
                let ecran = ctx.screen_rect();
                ui.painter().rect_filled(
                    ecran,
                    0.0,
                    Color32::from_black_alpha((progression * 160.0) as u8),
                );
                if ui.allocate_rect(ecran, egui::Sense::click()).clicked() {
                    clic_fond = true;
                }
            });

        // Tags sélectionnables pour ce repas (on retire Dessert, Entrée et les exclusions globales)
        let tags_repas: Vec<Tag> = Tag::TOUS
            .iter()
            .copied()
            .filter(|t| {
                *t != Tag::Dessert && *t != Tag::Entree && !self.config.tags_exclus.contains(t)
            })
            .collect();

        // (le fond est créé avant la fenêtre, donc la fenêtre est dessinée par-dessus)
        egui::Window::new(titre)
            .id(egui::Id::new("fenetre_options_repas"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, decalage])
            .open(&mut ouverte)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                ui.set_max_width(390.0);
                ui.checkbox(&mut self.config.list_entree[index], "Ajouter une entrée");
                ui.checkbox(&mut self.config.list_dessert[index], "Ajouter un dessert");
                ui.add_space(6.0);

                // --- Menus déroulants côte à côte : Imposés (gauche) / Exclus (droite) ---
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("Tags imposés au plat").color(TEXTE_DISCRET));
                    cols[0].menu_button("Imposer des tags", |ui| {
                        afficher_liste_tags_coches(
                            ui,
                            "tags_imposes_repas",
                            &mut self.recherche_tags_imposes,
                            &tags_repas,
                            240.0,
                            |ui, tag| {
                                let mut force = self.config.list_tag_force[index].contains(&tag);
                                if ui.checkbox(&mut force, tag.nom()).changed() {
                                    if force {
                                        self.config.list_tag_force[index].insert(tag);
                                        self.config.list_tags_exclus[index].remove(&tag);
                                    } else {
                                        self.config.list_tag_force[index].remove(&tag);
                                    }
                                }
                            },
                        );
                    });

                    cols[1].label(RichText::new("Tags exclus pour ce repas").color(TEXTE_DISCRET));
                    cols[1].menu_button("Exclure des tags", |ui| {
                        afficher_liste_tags_coches(
                            ui,
                            "tags_exclus_repas",
                            &mut self.recherche_tags_exclus_repas,
                            &tags_repas,
                            240.0,
                            |ui, tag| {
                                let mut exclu = self.config.list_tags_exclus[index].contains(&tag);
                                if ui.checkbox(&mut exclu, tag.nom()).changed() {
                                    if exclu {
                                        self.config.list_tags_exclus[index].insert(tag);
                                        self.config.list_tag_force[index].remove(&tag);
                                    } else {
                                        self.config.list_tags_exclus[index].remove(&tag);
                                    }
                                }
                            },
                        );
                    });
                });

                // --- Tableau scrollable sous les menus déroulants (forcés à gauche, exclus à droite) ---
                let forces: Vec<Tag> = Tag::TOUS
                    .iter()
                    .copied()
                    .filter(|t| self.config.list_tag_force[index].contains(t))
                    .collect();
                let exclus: Vec<Tag> = Tag::TOUS
                    .iter()
                    .copied()
                    .filter(|t| self.config.list_tags_exclus[index].contains(t))
                    .collect();

                if !forces.is_empty() || !exclus.is_empty() {
                    ui.add_space(6.0);
                    let mut force_a_retirer: Option<Tag> = None;
                    let mut exclu_a_retirer: Option<Tag> = None;

                    carte(CARD)
                        .inner_margin(egui::Margin::same(8.0))
                        .show(ui, |ui| {
                            let largeur_totale = ui.available_width();
                            let largeur_col = ((largeur_totale - 14.0) * 0.5).max(120.0);

                            let rep = egui::ScrollArea::vertical()
                                .id_source("scroll_tableau_tags_repas")
                                .max_height(150.0)
                                .show(ui, |ui| {
                                    egui::Grid::new("tableau_tags_repas")
                                        .num_columns(2)
                                        .min_col_width(largeur_col)
                                        .spacing([14.0, 5.0])
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Imposés ({})",
                                                    forces.len()
                                                ))
                                                .size(12.0)
                                                .strong()
                                                .color(eclaircir(OK, 0.45)),
                                            );
                                            ui.label(
                                                RichText::new(format!("Exclus ({})", exclus.len()))
                                                    .size(12.0)
                                                    .strong()
                                                    .color(eclaircir(KO, 0.45)),
                                            );
                                            ui.end_row();

                                            let nb_lignes = forces.len().max(exclus.len());
                                            for ligne in 0..nb_lignes {
                                                if let Some(&tag) = forces.get(ligne) {
                                                    if puce_supprimable(ui, tag.nom(), OK) {
                                                        force_a_retirer = Some(tag);
                                                    }
                                                } else {
                                                    ui.label("");
                                                }

                                                if let Some(&tag) = exclus.get(ligne) {
                                                    if puce_supprimable(ui, tag.nom(), KO) {
                                                        exclu_a_retirer = Some(tag);
                                                    }
                                                } else {
                                                    ui.label("");
                                                }
                                                ui.end_row();
                                            }
                                        });
                                });

                            // Séparateur vertical central du tableau
                            let rect = rep.inner_rect;
                            ui.painter().vline(
                                rect.center().x,
                                rect.y_range(),
                                Stroke::new(1.0, Color32::from_rgb(58, 63, 77)),
                            );
                        });

                    if let Some(tag) = force_a_retirer {
                        self.config.list_tag_force[index].remove(&tag);
                    }
                    if let Some(tag) = exclu_a_retirer {
                        self.config.list_tags_exclus[index].remove(&tag);
                    }
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Fermer").clicked() {
                        fermer = true;
                    }
                    if forces.len() + exclus.len() > 1 && ui.button("Tout effacer").clicked() {
                        self.config.list_tag_force[index].clear();
                        self.config.list_tags_exclus[index].clear();
                    }
                });
            });

        // Le fond sombre peut avoir été remonté au premier plan par le clic qui a fermé la fenêtre
        // précédente (egui garde l'ordre des calques d'une ouverture à l'autre) : on remet la
        // fenêtre explicitement au-dessus, sinon elle apparaît cachée sous le fond et inutilisable.
        ctx.move_to_top(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("fenetre_options_repas"),
        ));

        if !ouverte || fermer || clic_fond {
            self.options_repas = None;
            self.recherche_tags_imposes.clear();
            self.recherche_tags_exclus_repas.clear();
        }
    }

    /// Génère la semaine prochaine dans `apercu` (sans toucher au planning tant qu'elle n'est pas acceptée)
    pub fn generer_apercu(&mut self) {
        let mut w = self.base_semaine_prochaine();
        generateMenu(&mut w, &self.recettes, &self.config, self.duree_max());
        self.apercu = Some(w);
        self.message_apercu = None;
    }

    /// Aperçu de la semaine générée : bouton 🔄 par repas, puis Accepter / Annuler
    fn afficher_apercu(&mut self, ui: &mut egui::Ui) {
        let Some(mut w) = self.apercu.take() else {
            return;
        };
        let numero = w.numero();
        let mut accepter = false;
        let mut annuler = false;
        let mut tout = false;
        let mut recharge: Option<(usize, usize, Partie)> = None;

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Aperçu : semaine {}", numero))
                    .size(17.0)
                    .strong()
                    .color(ACCENT),
            );
            pastille(ui, &format!("Cuisine : {} min", getSumDuration(&w)), ACCENT);
            let bouton =
                egui::Button::new(RichText::new("Accepter").strong().color(SUR_OK)).fill(OK);
            if ui
                .add(bouton)
                .on_hover_text(format!(
                    "Remplace la semaine {} du planning par cet aperçu",
                    numero
                ))
                .clicked()
            {
                accepter = true;
            }
            if ui
                .button("Tout regénérer")
                .on_hover_text(format!("Nouveau tirage pour la semaine {}", numero))
                .clicked()
            {
                tout = true;
            }
            if ui.button("Annuler").clicked() {
                annuler = true;
            }
        });
        ui.add_space(4.0);

        let nb_jours = w.days.len().max(1);
        let largeur_col = ((ui.available_width() - 80.0 - 6.0 * (nb_jours as f32 + 1.0))
            / nb_jours as f32)
            .clamp(120.0, 230.0);

        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                egui::Grid::new("apercu_semaine")
                    .spacing([6.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("S{}", numero))
                                .size(13.0)
                                .strong()
                                .color(TEXTE_DISCRET),
                        );
                        for day in &w.days {
                            let couleur = if est_aujourdhui(&day.date) {
                                ACCENT
                            } else {
                                TEXTE_DISCRET
                            };
                            ui.vertical_centered(|ui| {
                                ui.set_width(largeur_col);
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        jour_court(&day.date),
                                        nombre(&day.date, "%d")
                                    ))
                                    .strong()
                                    .color(couleur),
                                );
                            });
                        }
                        ui.end_row();

                        for i in 0..4 {
                            ui.label(
                                RichText::new(REPAS_NOMS[i])
                                    .size(12.5)
                                    .strong()
                                    .color(REPAS_COULEURS[i]),
                            );
                            for (d, day) in w.days.iter().enumerate() {
                                ui.vertical(|ui| {
                                    ui.set_width(largeur_col);
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    let couleur = REPAS_COULEURS[i];
                                    let idx = Config::indice(i, d, nb_jours);
                                    match day.menu.get(i) {
                                        Some(repas) if repas.nbPersonne > 0 => {
                                            if let Some(e) = &repas.entree {
                                                if ligne_apercu(
                                                    ui,
                                                    "E",
                                                    Some(e),
                                                    couleur,
                                                    largeur_col,
                                                    &format!(
                                                        "Recharger l'entrée (semaine {})",
                                                        numero
                                                    ),
                                                ) {
                                                    recharge = Some((d, i, Partie::Entree));
                                                }
                                            } else if self.config.entree_prevue(idx) {
                                                ui.label(
                                                    RichText::new("Entrée : aucune recette taguée")
                                                        .size(11.5)
                                                        .color(KO),
                                                );
                                            }

                                            if ligne_apercu(
                                                ui,
                                                "",
                                                repas.recette.as_ref(),
                                                couleur,
                                                largeur_col,
                                                &format!("Recharger ce repas (semaine {})", numero),
                                            ) {
                                                recharge = Some((d, i, Partie::Plat));
                                            }

                                            if let Some(x) = &repas.dessert {
                                                if ligne_apercu(
                                                    ui,
                                                    "D",
                                                    Some(x),
                                                    couleur,
                                                    largeur_col,
                                                    &format!(
                                                        "Recharger le dessert (semaine {})",
                                                        numero
                                                    ),
                                                ) {
                                                    recharge = Some((d, i, Partie::Dessert));
                                                }
                                            } else if self.config.dessert_prevu(idx) {
                                                ui.label(
                                                    RichText::new(
                                                        "Dessert : aucune recette taguée",
                                                    )
                                                    .size(11.5)
                                                    .color(KO),
                                                );
                                            }
                                        }
                                        _ => {
                                            ui.add_sized(
                                                [largeur_col, 24.0],
                                                egui::Label::new(
                                                    RichText::new("—").color(TEXTE_DISCRET),
                                                ),
                                            );
                                        }
                                    }
                                });
                            }
                            ui.end_row();
                        }
                    });
            });

        if accepter {
            if self.semaines.len() > 1 {
                self.semaines[1] = w;
            } else {
                self.semaines.push(w);
            }
            saveWeeks("schedule.json", &self.semaines);
            self.message_apercu = Some(format!("Semaine {} enregistrée dans le planning.", numero));
            return;
        }
        if annuler {
            return;
        }
        if let Some((d, r, partie)) = recharge {
            regenerer_repas(&mut w, d, r, partie, &self.recettes, &self.config);
        }
        if tout {
            generateMenu(&mut w, &self.recettes, &self.config, self.duree_max());
        }
        self.apercu = Some(w);
    }

    /// Détecte le changement de semaine quand l'appli reste ouverte : retire la semaine terminée,
    /// génère la suivante (et l'envoie dans la liste de courses si l'envoi auto est activé).
    /// Appelée à chaque frame : tant que la semaine n'est pas finie, le test ne coûte presque rien.
    pub fn verifier_changement_semaine(&mut self, ctx: &egui::Context) {
        // Réveil régulier même si l'utilisateur ne touche à rien (sinon egui ne redessine pas
        // et on ne verrait ni minuit ni la fin de la semaine)
        ctx.request_repaint_after(std::time::Duration::from_secs(60));

        let maintenant = Local::now();
        if !self
            .semaines
            .first()
            .map_or(false, |s| s.est_terminee(maintenant))
        {
            return;
        }

        let duree_max = self.config.duree_max;
        let (retirees, nouvelles) =
            mettre_a_jour_semaines(&mut self.semaines, &self.recettes, &self.config, duree_max);
        saveWeeks("schedule.json", &self.semaines);
        println!(
            "[SEMAINE] {} semaine(s) terminée(s) retirée(s), {} nouvelle(s) générée(s)",
            retirees,
            nouvelles.len()
        );

        // On suit la semaine que l'utilisateur regardait (elle a avancé d'un cran)
        self.id_week = self
            .id_week
            .saturating_sub(retirees)
            .min(self.semaines.len().saturating_sub(1));

        // L'aperçu et la fenêtre d'options concernaient l'ancienne « semaine prochaine »
        self.apercu = None;
        self.message_apercu = None;
        self.options_repas = None;

        if self.config.auto_send_sl && self.envoi_en_cours.is_none() {
            if let Some(derniere) = nouvelles.last() {
                self.envoyer_ingredients(derniere);
            }
        }
    }

    /// Fenêtre de confirmation avant de supprimer une recette
    fn fenetre_suppression(&mut self, ctx: &egui::Context) {
        let Some(i) = self.suppression_en_attente else {
            return;
        };
        if i >= self.recettes.len() {
            self.suppression_en_attente = None;
            return;
        }
        let nom = self.recettes[i].name.clone();
        let mut confirmer = false;
        let mut annuler = false;

        egui::Window::new("Supprimer la recette")
            .id(egui::Id::new("fenetre_suppression_recette"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_min_width(260.0);
                ui.label(format!("Supprimer définitivement « {} » ?", nom));
                ui.label(
                    RichText::new("Les menus déjà générés ne sont pas modifiés.")
                        .size(12.5)
                        .color(TEXTE_DISCRET),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let bouton = egui::Button::new(
                        RichText::new("Supprimer").strong().color(Color32::WHITE),
                    )
                    .fill(KO);
                    if ui.add(bouton).clicked() {
                        confirmer = true;
                    }
                    if ui.button("Annuler").clicked() {
                        annuler = true;
                    }
                });
            });

        if confirmer {
            self.recettes.remove(i);
            // les index des recettes ont changé : on vide ce qui en dépend
            self.cache_recettes.clear();
            self.hauteurs_recettes.clear();
            self.sauvegarder_recettes();
        }
        if confirmer || annuler {
            self.suppression_en_attente = None;
        }
    }

    /// Semaine sélectionnée (ou une semaine vide si aucune n'existe)
    pub fn semaine_affichee(&self) -> Week {
        if let Some(semaine) = self.semaines.get(self.id_week) {
            semaine.clone()
        } else {
            let mut semaine = Week {
                days: vec![],
                tMax: 200,
            };
            semaine.generate_this_week();
            semaine
        }
    }

    // -----------------------------------------------------------------
    //  ENVOI MANUEL DES INGREDIENTS (liste de courses)
    // -----------------------------------------------------------------
    /// Lance l'envoi des ingrédients de `semaine` dans un thread (l'interface ne gèle pas)
    pub fn envoyer_ingredients(&mut self, semaine: &Week) {
        let mut config = self.config.clone();
        let liste = creer_liste_courses(semaine);
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let resultat = match config.send_ingredients_to_room(&liste) {
                Ok(()) => Ok(config.c_liste.clone()),
                Err(e) => Err(e.to_string()),
            };
            let _ = tx.send(resultat);
        });

        self.envoi_en_cours = Some(rx);
        self.message_envoi = None;
    }

    /// A appeler à chaque frame : récupère le résultat de l'envoi quand il est terminé
    pub fn verifier_envoi(&mut self, ctx: &egui::Context) {
        let Some(resultat) = self.envoi_en_cours.as_ref().map(|rx| rx.try_recv()) else {
            return;
        };

        match resultat {
            Ok(Ok(code)) => {
                // Si un nouveau code de salon a été généré, on le garde
                if code != self.config.c_liste {
                    self.config.c_liste = code;
                    self.config.save("config.json");
                }
                self.message_envoi = Some((
                    "Ingrédients envoyés dans la liste de courses !".to_string(),
                    true,
                ));
                self.envoi_en_cours = None;
            }
            Ok(Err(erreur)) => {
                self.message_envoi = Some((format!("Échec de l'envoi : {}", erreur), false));
                self.envoi_en_cours = None;
            }
            Err(TryRecvError::Empty) => {
                // Toujours en cours : on redemande une frame bientôt
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
            Err(TryRecvError::Disconnected) => {
                self.message_envoi = Some(("L'envoi a été interrompu.".to_string(), false));
                self.envoi_en_cours = None;
            }
        }
    }

    // -----------------------------------------------------------------
    //  BARRES
    // -----------------------------------------------------------------
    pub fn barre_navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Planificateur de Menus")
                    .size(18.0)
                    .strong()
                    .color(ACCENT),
            );
            ui.add_space(18.0);

            if matches!(self.page, Page::Recette | Page::Edition) {
                if ui.button("< Retour").clicked() {
                    self.recette_courante = None;
                    self.edition = None;
                    self.page = self.page_precedente.clone();
                }
            } else {
                let onglets = [
                    ("Aujourd'hui", Page::Acceuil),
                    ("Semaine", Page::Week),
                    ("Recettes", Page::Recettes),
                    ("Réglages", Page::Config),
                ];
                for (nom, page) in onglets {
                    let actif = self.page == page;
                    if ui
                        .selectable_label(actif, RichText::new(nom).size(15.0))
                        .clicked()
                        && !actif
                    {
                        if page == Page::Week {
                            self.id_week = 0;
                        }
                        self.page = page;
                    }
                }
            }
        });
    }

    pub fn pied_de_page(&mut self, ui: &mut egui::Ui) {
        // Réglages : aperçu de la semaine générée (à accepter)
        if matches!(self.page, Page::Config) && self.apercu.is_some() {
            self.afficher_apercu(ui);
            ui.add_space(4.0);
        }

        ui.horizontal(|ui| {
            let bouton = egui::Button::new(RichText::new("Enregistrer").strong().color(SUR_ACCENT))
                .fill(ACCENT);
            if ui.add(bouton).clicked() {
                match self.page {
                    Page::Config => {
                        self.config.duree_max = self
                            .duree_max_config
                            .parse()
                            .unwrap_or(self.config.duree_max);
                        self.config.save("config.json");
                    }
                    Page::Recettes => self.sauvegarder_recettes(),
                    _ => {}
                }
            }
        });
    }

    // -----------------------------------------------------------------
    //  PAGE : AUJOURD'HUI
    // -----------------------------------------------------------------
    pub fn afficher_accueil(&mut self, ui: &mut egui::Ui, aujd: &Day) {
        let heure = Local::now().hour();
        let repas_courant = if heure > 16 {
            3
        } else if heure > 10 {
            1
        } else {
            0
        };
        let mut a_ouvrir: Option<Recette> = None;

        ui.add_space(4.0);
        ui.label(
            RichText::new("Menu du jour")
                .size(13.0)
                .color(TEXTE_DISCRET),
        );
        ui.label(RichText::new(date_longue(&aujd.date)).size(28.0).strong());
        ui.add_space(10.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            if aujd.menu.is_empty() {
                ui.label(RichText::new("Aucun menu prévu aujourd'hui.").color(TEXTE_DISCRET));
            }

            for (i, repas) in aujd.menu.iter().enumerate() {
                let k = i.min(3);
                let couleur = REPAS_COULEURS[k];
                let courant = i == repas_courant;
                let bordure = if courant {
                    Stroke::new(1.5, couleur)
                } else {
                    Stroke::new(0.0, Color32::TRANSPARENT)
                };

                carte(CARD).stroke(bordure).show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    ui.horizontal(|ui| {
                        ui.label(RichText::new(REPAS_NOMS[k]).strong().color(couleur));
                        if courant {
                            pastille(ui, "maintenant", couleur);
                        }
                    });

                    if let Some(e) = &repas.entree {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Entrée :").color(TEXTE_DISCRET));
                            ui.label(RichText::new(&e.name).strong());
                            if ui.small_button("Voir").clicked() {
                                a_ouvrir = Some(e.clone());
                            }
                        });
                    }

                    match &repas.recette {
                        Some(r) => {
                            ui.label(RichText::new(&r.name).size(20.0).strong());
                            ui.horizontal(|ui| {
                                pastille(ui, &personnes(repas.nbPersonne), TEXTE_DISCRET);
                                pastille(ui, &format!("{} min", r.duree), TEXTE_DISCRET);
                                if r.est_reste {
                                    pastille(ui, "reste d'un repas précédent", TEXTE_DISCRET);
                                }
                            });
                            ui.add_space(2.0);
                            let bouton = egui::Button::new(
                                RichText::new("Voir la recette").strong().color(SUR_ACCENT),
                            )
                            .fill(couleur);
                            if ui.add(bouton).clicked() {
                                a_ouvrir = Some(r.clone());
                            }
                        }
                        None => {
                            ui.label(RichText::new("Pas de repas prévu").color(TEXTE_DISCRET));
                        }
                    }

                    if let Some(x) = &repas.dessert {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Dessert :").color(TEXTE_DISCRET));
                            ui.label(RichText::new(&x.name).strong());
                            if ui.small_button("Voir").clicked() {
                                a_ouvrir = Some(x.clone());
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }
        });

        if let Some(r) = a_ouvrir {
            self.recette_courante = Some(r);
            self.page_precedente = Page::Acceuil;
            self.page = Page::Recette;
        }
    }

    // -----------------------------------------------------------------
    //  PAGE : FICHE RECETTE (ingrédients à gauche, étapes à droite)
    // -----------------------------------------------------------------
    pub fn afficher_recette(&mut self, ui: &mut egui::Ui) {
        let r = match &self.recette_courante {
            Some(r) => r.clone(),
            None => {
                ui.label("Aucune recette sélectionnée.");
                return;
            }
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(&r.name).size(30.0).strong());
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                pastille(ui, &personnes(r.nbPersonne), ACCENT);
                pastille(ui, &format!("{} min", r.duree), ACCENT);
            });
            ui.add_space(14.0);

            let largeur_gauche = (ui.available_width() * 0.36).clamp(240.0, 380.0);

            ui.horizontal_top(|ui| {
                // ---- Colonne de gauche : ingrédients ----
                ui.vertical(|ui| {
                    ui.set_width(largeur_gauche);
                    carte(CARD).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("Ingrédients")
                                .size(18.0)
                                .strong()
                                .color(ACCENT),
                        );
                        ui.add_space(4.0);
                        egui::Grid::new("grille_ingredients")
                            .num_columns(2)
                            .spacing([16.0, 6.0])
                            .show(ui, |ui| {
                                for (nom, quantite) in ingredients_tries(&r.ingredients) {
                                    ui.label(nom);
                                    ui.label(RichText::new(quantite).strong());
                                    ui.end_row();
                                }
                            });
                    });
                });

                ui.add_space(10.0);

                // ---- Colonne de droite : préparation ----
                ui.vertical(|ui| {
                    let reste = ui.available_width();
                    ui.set_width(reste);

                    ui.label(
                        RichText::new("Préparation")
                            .size(18.0)
                            .strong()
                            .color(ACCENT),
                    );
                    ui.add_space(4.0);

                    let liste = etapes(&r.recette);
                    if liste.is_empty() {
                        ui.label(RichText::new("Pas d'instructions.").color(TEXTE_DISCRET));
                    }
                    for (n, texte) in liste.iter().enumerate() {
                        carte(CARD).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_top(|ui| {
                                ui.label(
                                    RichText::new(format!("{}", n + 1))
                                        .size(22.0)
                                        .strong()
                                        .color(ACCENT),
                                );
                                ui.add_space(4.0);
                                let largeur_texte = ui.available_width();
                                ui.vertical(|ui| {
                                    ui.set_width(largeur_texte);
                                    ui.label(RichText::new(texte).size(16.5));
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                });
            });
        });
    }

    // -----------------------------------------------------------------
    //  PAGE : SEMAINE (compacte)
    // -----------------------------------------------------------------
    pub fn afficher_semaine(&mut self, ui: &mut egui::Ui, semaine: &Week) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.id_week > 0, egui::Button::new("<"))
                .clicked()
            {
                self.id_week -= 1;
            }

            let titre = match (semaine.days.first(), semaine.days.last()) {
                (Some(debut), Some(fin)) => format!(
                    "Semaine {} · du {} au {}",
                    semaine.numero(),
                    date_courte(&debut.date),
                    date_courte(&fin.date)
                ),
                _ => "Semaine".to_string(),
            };
            ui.label(RichText::new(titre).size(22.0).strong());

            if ui
                .add_enabled(
                    self.id_week + 1 < self.semaines.len(),
                    egui::Button::new(">"),
                )
                .clicked()
            {
                self.id_week += 1;
            }

            if self.id_week == 0 {
                pastille(ui, "en cours", OK);
            }
            pastille(
                ui,
                &format!("Cuisine : {} min", getSumDuration(semaine)),
                ACCENT,
            );
        });
        ui.add_space(8.0);

        carte(CARD).show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.afficher_grille_semaine(ui, semaine);
        });

        // Envoi manuel : uniquement quand l'envoi automatique est désactivé
        if !self.config.auto_send_sl {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let en_cours = self.envoi_en_cours.is_some();
                let texte = if en_cours {
                    "Envoi en cours..."
                } else {
                    "Envoyer les ingrédients de cette semaine"
                };
                let bouton =
                    egui::Button::new(RichText::new(texte).strong().color(SUR_ACCENT)).fill(ACCENT);
                if ui
                    .add_enabled(!en_cours, bouton)
                    .on_hover_text(
                        "Les quantités s'ajoutent à la liste de courses existante : n'envoie qu'une fois par semaine.",
                    )
                    .clicked()
                {
                    self.envoyer_ingredients(semaine);
                }

                if let Some((message, succes)) = &self.message_envoi {
                    let couleur = if *succes { OK } else { KO };
                    ui.label(RichText::new(message).color(couleur));
                }
            });
        }

        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Clique sur une recette pour ouvrir sa fiche (le survol affiche le nom complet).",
            )
            .size(12.5)
            .color(TEXTE_DISCRET),
        );
    }

    /// Grille compacte d'une semaine.
    /// - page Semaine : une pastille cliquable par repas (+ entrée / dessert s'il y en a)
    /// - page Réglages : nombre de mangeurs, entrée / dessert à cocher, tags forcés et tags exclus pour chaque repas
    pub fn afficher_grille_semaine(&mut self, ui: &mut egui::Ui, week: &Week) {
        let mode_config = matches!(self.page, Page::Config);
        if mode_config {
            self.config.normaliser();
        }
        let nb_jours = week.days.len().max(1);
        let espacement = 6.0;
        let largeur_libelle = 78.0;
        let min_col = if mode_config { 112.0 } else { 96.0 };
        let largeur_col =
            ((ui.available_width() - largeur_libelle - espacement * (nb_jours as f32 + 1.0))
                / nb_jours as f32)
                .clamp(min_col, 200.0);
        let max_caracteres = ((largeur_col - 18.0) / 6.6).max(6.0) as usize;
        let numero = week.numero();

        let mut recette_cliquee: Option<Recette> = None;

        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("grille_semaine")
                .spacing([espacement, espacement])
                .show(ui, |ui| {
                    // --- EN-TÊTE : numéro de semaine + jours ---
                    ui.label(
                        RichText::new(format!("S{}", numero))
                            .size(13.0)
                            .strong()
                            .color(TEXTE_DISCRET),
                    )
                    .on_hover_text(format!("Semaine {}", numero));
                    for day in &week.days {
                        let couleur = if est_aujourdhui(&day.date) {
                            ACCENT
                        } else {
                            TEXTE_DISCRET
                        };
                        // Dans les réglages on n'affiche que le jour (pas la date)
                        let titre = if mode_config {
                            jour_court(&day.date).to_string()
                        } else {
                            format!("{} {}", jour_court(&day.date), nombre(&day.date, "%d"))
                        };
                        ui.vertical_centered(|ui| {
                            ui.set_width(largeur_col);
                            ui.label(RichText::new(titre).strong().color(couleur));
                        });
                    }
                    ui.end_row();

                    // --- LIGNES : un repas par ligne ---
                    for i in 0..4 {
                        ui.label(
                            RichText::new(REPAS_NOMS[i])
                                .size(13.0)
                                .strong()
                                .color(REPAS_COULEURS[i]),
                        );

                        for (d, day) in week.days.iter().enumerate() {
                            if mode_config {
                                let index = i * week.days.len() + d;
                                if index < self.config.list_nb_mangeur.len() {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        // Centre le bloc [-] [n] [+] [⚙] (112 px de large) dans la colonne
                                        ui.add_space(((largeur_col - 112.0) / 2.0).max(0.0));
                                        if ui
                                            .add_sized([22.0, 24.0], egui::Button::new("-"))
                                            .clicked()
                                        {
                                            add_value(&mut self.config.list_nb_mangeur[index], -1);
                                        }
                                        let n = self.config.list_nb_mangeur[index];
                                        let (fond, texte) = if n > 0 {
                                            (OK, SUR_OK)
                                        } else {
                                            (Color32::from_rgb(170, 55, 55), Color32::WHITE)
                                        };
                                        ui.add_sized(
                                            [32.0, 24.0],
                                            egui::Button::new(
                                                RichText::new(n.to_string()).strong().color(texte),
                                            )
                                            .fill(fond),
                                        );
                                        if ui
                                            .add_sized([22.0, 24.0], egui::Button::new("+"))
                                            .clicked()
                                        {
                                            add_value(&mut self.config.list_nb_mangeur[index], 1);
                                        }

                                        // Options du repas (entrée, dessert, tags) dans une mini fenêtre
                                        let mut options: Vec<String> = Vec::new();
                                        if self.config.list_entree[index] {
                                            options.push("Entrée".to_string());
                                        }
                                        if self.config.list_dessert[index] {
                                            options.push("Dessert".to_string());
                                        }
                                        for &t in Tag::TOUS.iter() {
                                            if self.config.list_tag_force[index].contains(&t) {
                                                options.push(t.nom().to_string());
                                            }
                                        }
                                        for &t in Tag::TOUS.iter() {
                                            if self.config.list_tags_exclus[index].contains(&t) {
                                                options.push(format!("Sauf {}", t.nom()));
                                            }
                                        }
                                        let survol = if options.is_empty() {
                                            "Options du repas (entrée, dessert, tags)".to_string()
                                        } else {
                                            format!("Options : {}", options.join(", "))
                                        };
                                        let bouton_options = if options.is_empty() {
                                            egui::Button::new("⚙")
                                        } else {
                                            egui::Button::new(RichText::new("⚙").color(TEXTE))
                                                .fill(CARD_HOVER)
                                        };
                                        if ui
                                            .add_sized([26.0, 24.0], bouton_options)
                                            .on_hover_text(survol)
                                            .clicked()
                                        {
                                            self.options_repas =
                                                if self.options_repas == Some((i, d)) {
                                                    None
                                                } else {
                                                    Some((i, d))
                                                };
                                        }
                                    });
                                } else {
                                    ui.label("?");
                                }
                            } else {
                                let repas = day.menu.get(i);
                                let couleur = REPAS_COULEURS[i];
                                ui.vertical(|ui| {
                                    ui.set_width(largeur_col);
                                    ui.spacing_mut().item_spacing.y = 3.0;

                                    // Entrée
                                    if let Some(e) = repas.and_then(|x| x.entree.as_ref()) {
                                        let texte =
                                            tronquer(&format!("E · {}", e.name), max_caracteres);
                                        if bouton_recette(
                                            ui,
                                            &texte,
                                            couleur,
                                            largeur_col,
                                            22.0,
                                            11.5,
                                            format!("Entrée : {} - {} min", e.name, e.duree),
                                        )
                                        .clicked()
                                        {
                                            recette_cliquee = Some(e.clone());
                                        }
                                    }

                                    // Plat principal
                                    match repas.and_then(|x| x.recette.as_ref()) {
                                        Some(recette) => {
                                            let nom = if recette.est_reste {
                                                format!("(reste) {}", recette.name)
                                            } else {
                                                recette.name.clone()
                                            };
                                            if bouton_recette(
                                                ui,
                                                &tronquer(&nom, max_caracteres),
                                                couleur,
                                                largeur_col,
                                                28.0,
                                                12.5,
                                                format!("{} - {} min", recette.name, recette.duree),
                                            )
                                            .clicked()
                                            {
                                                recette_cliquee = Some(recette.clone());
                                            }
                                        }
                                        None => {
                                            ui.add_sized(
                                                [largeur_col, 28.0],
                                                egui::Label::new(
                                                    RichText::new("—").color(TEXTE_DISCRET),
                                                ),
                                            );
                                        }
                                    }

                                    // Dessert
                                    if let Some(x) = repas.and_then(|x| x.dessert.as_ref()) {
                                        let texte =
                                            tronquer(&format!("D · {}", x.name), max_caracteres);
                                        if bouton_recette(
                                            ui,
                                            &texte,
                                            couleur,
                                            largeur_col,
                                            22.0,
                                            11.5,
                                            format!("Dessert : {} - {} min", x.name, x.duree),
                                        )
                                        .clicked()
                                        {
                                            recette_cliquee = Some(x.clone());
                                        }
                                    }
                                });
                            }
                        }
                        ui.end_row();
                    }
                });
        });

        if let Some(r) = recette_cliquee {
            self.recette_courante = Some(r);
            self.page_precedente = self.page.clone();
            self.page = Page::Recette;
        }
    }

    // -----------------------------------------------------------------
    //  PAGE : REGLAGES
    // -----------------------------------------------------------------
    pub fn afficher_config(&mut self, ui: &mut egui::Ui, semaine: &Week) {
        let mut generer = false;

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("Réglages").size(26.0).strong());
            ui.add_space(8.0);

            // ---- Repas de la semaine ----
            carte(CARD).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titre_section(ui, "Repas de la semaine");
                ui.label(
                    RichText::new(format!(
                        "0 (rouge) = pas de repas prévu. Bouton ⚙ : entrée, dessert, tags imposés et tags exclus pour ce repas. (affichage : semaine {})",
                        semaine.numero()
                    ))
                    .size(12.5)
                    .color(TEXTE_DISCRET),
                );
                ui.add_space(6.0);
                self.afficher_grille_semaine(ui, semaine);
            });
            ui.add_space(10.0);

            // ---- Génération des menus (gauche) | Liste de courses (droite) ----
            ui.columns(2, |cols| {
                carte(CARD).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    titre_section(ui, "Génération des menus");

                    ui.horizontal_wrapped(|ui| {
                        ui.label("Durée maximale de cuisine par semaine :");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.duree_max_config)
                                .desired_width(60.0),
                        );
                        ui.label("min");
                    });

                    ui.horizontal_wrapped(|ui| {
                        interrupteur(ui, &mut self.config.is_recette_filtre);
                        ui.label("Exclure les recettes hors saison");
                    });

                    ui.horizontal_wrapped(|ui| {
                        ui.menu_button("Exclure des tags", |ui| {
                            afficher_liste_tags_coches(
                                ui,
                                "tags_exclus_global",
                                &mut self.recherche_tags_exclus_global,
                                &Tag::TOUS,
                                260.0,
                                |ui, tag| {
                                    let mut exclu = self.config.tags_exclus.contains(&tag);
                                    if ui.checkbox(&mut exclu, tag.nom()).changed() {
                                        if exclu {
                                            self.config.tags_exclus.insert(tag);
                                            for force in self.config.list_tag_force.iter_mut() {
                                                force.remove(&tag);
                                            }
                                            for exclus_repas in
                                                self.config.list_tags_exclus.iter_mut()
                                            {
                                                exclus_repas.remove(&tag);
                                            }
                                        } else {
                                            self.config.tags_exclus.remove(&tag);
                                        }
                                    }
                                },
                            );
                        });

                        let mut a_retirer: Option<Tag> = None;
                        for &tag in Tag::TOUS.iter() {
                            if self.config.tags_exclus.contains(&tag)
                                && puce_supprimable(ui, tag.nom(), KO)
                            {
                                a_retirer = Some(tag);
                            }
                        }
                        if let Some(tag) = a_retirer {
                            self.config.tags_exclus.remove(&tag);
                        }

                        if self.config.tags_exclus.len() > 1
                            && ui.small_button("Tout effacer").clicked()
                        {
                            self.config.tags_exclus.clear();
                        }
                    });

                    ui.add_space(6.0);
                    let texte = match self.semaines.get(1) {
                        Some(w) => format!("Générer un aperçu de la semaine {}", w.numero()),
                        None => "Générer un aperçu de la semaine prochaine".to_string(),
                    };
                    if ui.button(texte).clicked() {
                        generer = true;
                    }
                    ui.label(
                        RichText::new(
                            "L'aperçu s'affiche en bas de la page : il ne remplace la semaine qu'une fois accepté.",
                        )
                        .size(12.5)
                        .color(TEXTE_DISCRET),
                    );
                    if let Some(message) = &self.message_apercu {
                        ui.label(RichText::new(message).color(OK));
                    }
                });

                carte(CARD).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    titre_section(ui, "Liste de courses partagée");

                    ui.horizontal_wrapped(|ui| {
                        interrupteur(ui, &mut self.config.auto_send_sl);
                        ui.label("Envoyer automatiquement le menu dans la liste de courses");
                    });

                    if self.config.auto_send_sl {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let a_un_code = self.config.c_liste.len() == 6;
                            if a_un_code {
                                ui.label("Code :");
                                ui.label(
                                    RichText::new(&self.config.c_liste)
                                        .size(20.0)
                                        .strong()
                                        .color(ACCENT),
                                );
                            }
                            let texte = if a_un_code {
                                "Régénérer un code"
                            } else {
                                "Générer un code"
                            };
                            if ui.button(texte).clicked() {
                                if let Err(e) = self.config.ensure_room_code() {
                                    eprintln!("[ROOM ERREUR] {}", e);
                                }
                            }
                        });
                    }
                });
            });
            ui.add_space(10.0);
        });

        self.fenetre_options(ui.ctx(), semaine);

        if generer {
            self.generer_apercu();
        }
    }

    // -----------------------------------------------------------------
    //  PAGE : RECETTES (activer / désactiver, filtrer, modifier, ajouter)
    // -----------------------------------------------------------------
    pub fn afficher_recettes(&mut self, ui: &mut egui::Ui) {
        let mut ajouter = false;

        // Confirmation de suppression (fenêtre flottante)
        let ctx = ui.ctx().clone();
        self.fenetre_suppression(&ctx);

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Mes recettes").size(26.0).strong());
            let actives = self.recettes.iter().filter(|r| r.activable).count();
            pastille(
                ui,
                &format!("{} / {} actives", actives, self.recettes.len()),
                OK,
            );
            let bouton =
                egui::Button::new(RichText::new("+").size(18.0).strong().color(SUR_ACCENT))
                    .fill(ACCENT);
            if ui
                .add_sized([34.0, 28.0], bouton)
                .on_hover_text("Ajouter une recette")
                .clicked()
            {
                ajouter = true;
            }
        });
        ui.label(
            RichText::new(
                "Seules les recettes actives (encadrées en vert) servent à générer les menus. Pense à enregistrer.",
            )
            .size(12.5)
            .color(TEXTE_DISCRET),
        );
        ui.add_space(6.0);

        // ---- Recherche : nom, ingrédient ou tag ----
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.recherche)
                    .hint_text("Rechercher une recette, un ingrédient, un tag...")
                    .desired_width(320.0),
            );
            if !self.recherche.is_empty()
                && ui
                    .small_button("x")
                    .on_hover_text("Effacer la recherche")
                    .clicked()
            {
                self.recherche.clear();
            }
        });
        ui.add_space(4.0);

        // ---- Filtres : tags + durée de préparation ----
        ui.horizontal_wrapped(|ui| {
            ui.menu_button("Filtrer", |ui| {
                ui.set_min_width(230.0);
                ui.label(
                    RichText::new("+ inclure   ·   − exclure")
                        .size(11.5)
                        .color(TEXTE_DISCRET),
                );
                afficher_liste_tags_coches(
                    ui,
                    "tags_filtre_recettes",
                    &mut self.recherche_tags_filtre,
                    &Tag::TOUS,
                    280.0,
                    |ui, tag| {
                        let inclus = self.filtres_tags.contains(&tag);
                        let exclu = self.filtres_tags_exclus.contains(&tag);

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;

                            // Bouton d'inclusion (+)
                            let btn_plus = if inclus {
                                egui::Button::new(RichText::new("+").strong().color(SUR_OK))
                                    .fill(OK)
                            } else {
                                egui::Button::new(RichText::new("+").color(TEXTE_DISCRET))
                            };
                            if ui
                                .add_sized([22.0, 22.0], btn_plus)
                                .on_hover_text("Inclure ce tag")
                                .clicked()
                            {
                                if inclus {
                                    self.filtres_tags.remove(&tag);
                                } else {
                                    self.filtres_tags_exclus.remove(&tag);
                                    self.filtres_tags.insert(tag);
                                }
                            }

                            // Bouton d'exclusion (−)
                            let btn_moins = if exclu {
                                egui::Button::new(RichText::new("−").strong().color(Color32::WHITE))
                                    .fill(KO)
                            } else {
                                egui::Button::new(RichText::new("−").color(TEXTE_DISCRET))
                            };
                            if ui
                                .add_sized([22.0, 22.0], btn_moins)
                                .on_hover_text("Exclure ce tag")
                                .clicked()
                            {
                                if exclu {
                                    self.filtres_tags_exclus.remove(&tag);
                                } else {
                                    self.filtres_tags.remove(&tag);
                                    self.filtres_tags_exclus.insert(tag);
                                }
                            }

                            // Clic sur le nom : bascule l'inclusion
                            let couleur_nom = if inclus {
                                OK
                            } else if exclu {
                                KO
                            } else {
                                TEXTE
                            };
                            if ui
                                .add(
                                    egui::Label::new(RichText::new(tag.nom()).color(couleur_nom))
                                        .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                if inclus {
                                    self.filtres_tags.remove(&tag);
                                } else {
                                    self.filtres_tags_exclus.remove(&tag);
                                    self.filtres_tags.insert(tag);
                                }
                            }
                        });
                    },
                );
            });

            ui.separator();
            ui.checkbox(&mut self.filtre_duree_actif, "Durée ≤");
            ui.add_enabled(
                self.filtre_duree_actif,
                egui::DragValue::new(&mut self.filtre_duree_max)
                    .clamp_range(5..=600)
                    .speed(1.0)
                    .suffix(" min"),
            );
            for minutes in [15, 30, 60] {
                if ui.small_button(format!("{} min", minutes)).clicked() {
                    self.filtre_duree_actif = true;
                    self.filtre_duree_max = minutes;
                }
            }
            ui.separator();

            // Puces des tags inclus (orange)
            let mut a_retirer_inclus: Option<Tag> = None;
            for &tag in Tag::TOUS.iter() {
                if self.filtres_tags.contains(&tag) && puce_supprimable(ui, tag.nom(), ACCENT) {
                    a_retirer_inclus = Some(tag);
                }
            }
            if let Some(tag) = a_retirer_inclus {
                self.filtres_tags.remove(&tag);
            }

            // Puces des tags exclus (rouge)
            let mut a_retirer_exclu: Option<Tag> = None;
            for &tag in Tag::TOUS.iter() {
                if self.filtres_tags_exclus.contains(&tag)
                    && puce_supprimable(ui, &format!("Sauf {}", tag.nom()), KO)
                {
                    a_retirer_exclu = Some(tag);
                }
            }
            if let Some(tag) = a_retirer_exclu {
                self.filtres_tags_exclus.remove(&tag);
            }

            let nb_filtres = self.filtres_tags.len()
                + self.filtres_tags_exclus.len()
                + self.filtre_duree_actif as usize
                + !self.recherche.trim().is_empty() as usize;
            if nb_filtres > 1 && ui.small_button("Tout effacer").clicked() {
                self.filtres_tags.clear();
                self.filtres_tags_exclus.clear();
                self.filtre_duree_actif = false;
                self.recherche.clear();
            }
        });
        ui.add_space(8.0);

        // Recettes qui passent les filtres (tous les tags inclus + aucun tag exclu + durée + recherche)
        let mots: Vec<String> = normaliser(&self.recherche)
            .split_whitespace()
            .map(|m| m.to_string())
            .collect();
        let indices: Vec<usize> = (0..self.recettes.len())
            .filter(|&r| {
                let rec = &self.recettes[r];
                self.filtres_tags.iter().all(|t| rec.tags.contains(t))
                    && self
                        .filtres_tags_exclus
                        .iter()
                        .all(|t| !rec.tags.contains(t))
                    && (!self.filtre_duree_actif || rec.duree <= self.filtre_duree_max)
                    && correspond_recherche(rec, &mots)
            })
            .collect();
        let filtre_actif = !self.filtres_tags.is_empty()
            || !self.filtres_tags_exclus.is_empty()
            || self.filtre_duree_actif
            || !mots.is_empty();

        // "Tout cocher / décocher" : agit uniquement sur les recettes affichées
        // (donc sur le résultat des filtres, de la durée et de la recherche en cours)
        let toutes_cochees =
            !indices.is_empty() && indices.iter().all(|&r| self.recettes[r].activable);
        ui.horizontal(|ui| {
            let texte = if toutes_cochees {
                "Tout décocher"
            } else {
                "Tout cocher"
            };
            let aide = if filtre_actif {
                "Agit uniquement sur les recettes affichées (filtres et recherche en cours)"
            } else {
                "Agit sur toutes les recettes"
            };
            let bouton = egui::Button::new(format!("{} ({})", texte, indices.len()));
            if ui
                .add_enabled(!indices.is_empty(), bouton)
                .on_hover_text(aide)
                .clicked()
            {
                for &r in indices.iter() {
                    self.recettes[r].activable = !toutes_cochees;
                }
            }
            if filtre_actif {
                ui.label(
                    RichText::new(format!(
                        "{} recette(s) affichée(s) sur {}",
                        indices.len(),
                        self.recettes.len()
                    ))
                    .size(12.5)
                    .color(TEXTE_DISCRET),
                );
            }
        });
        ui.add_space(4.0);

        let mut a_ouvrir: Option<Recette> = None;
        let mut a_modifier: Option<usize> = None;
        let mut a_supprimer: Option<usize> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            let largeur = ui.available_width();

            for &r in indices.iter() {
                // Les cartes hors de l'écran ne sont pas dessinées : on réserve juste leur place
                // (hauteur mesurée la dernière fois qu'elles ont été affichées).
                let hauteur_estimee = self.hauteurs_recettes.get(&r).copied().unwrap_or(120.0);
                let zone = egui::Rect::from_min_size(
                    ui.next_widget_position(),
                    egui::vec2(largeur, hauteur_estimee),
                );
                if !ui.is_rect_visible(zone) {
                    ui.allocate_space(egui::vec2(largeur, hauteur_estimee));
                    ui.add_space(6.0);
                    continue;
                }

                let hors_saison = !self.recettes[r].is_valable();
                if !self.cache_recettes.contains_key(&r) {
                    let resume = ingredients_tries(&self.recettes[r].ingredients)
                        .iter()
                        .map(|(nom, quantite)| format!("{} ({})", nom, quantite))
                        .collect::<Vec<String>>()
                        .join("  ·  ");
                    let liste = etapes(&self.recettes[r].recette);
                    self.cache_recettes.insert(r, (resume, liste));
                }
                let (resume, liste_etapes) = self.cache_recettes[&r].clone();

                // Recette active = encadré vert
                let bordure = if self.recettes[r].activable {
                    Stroke::new(1.5, OK)
                } else {
                    Stroke::new(0.0, Color32::TRANSPARENT)
                };

                let rep = ui.push_id(r, |ui| {
                    carte(CARD)
                        .stroke(bordure)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());

                            ui.horizontal(|ui| {
                                if ui
                                    .button("✏")
                                    .on_hover_text("Modifier la recette")
                                    .clicked()
                                {
                                    a_modifier = Some(r);
                                }

                                if bouton_poubelle(ui).clicked() {
                                    a_supprimer = Some(r);
                                }

                                interrupteur(ui, &mut self.recettes[r].activable);

                                let couleur_nom = if self.recettes[r].activable {
                                    TEXTE
                                } else {
                                    TEXTE_DISCRET
                                };
                                ui.label(
                                    RichText::new(&self.recettes[r].name)
                                        .size(18.0)
                                        .strong()
                                        .color(couleur_nom),
                                );
                                pastille(
                                    ui,
                                    &format!("{} pers.", self.recettes[r].nbPersonne),
                                    TEXTE_DISCRET,
                                );
                                pastille(
                                    ui,
                                    &format!("{} min", self.recettes[r].duree),
                                    TEXTE_DISCRET,
                                );
                                if hors_saison {
                                    pastille(ui, "hors saison", ACCENT);
                                }
                                if ui.small_button("Voir la fiche").clicked() {
                                    a_ouvrir = Some(self.recettes[r].clone());
                                }
                            });

                            ui.add_space(2.0);
                            ui.label(RichText::new(resume).size(13.0).color(TEXTE_DISCRET));

                            // Tags de la recette (modifiables via le crayon)
                            if !self.recettes[r].tags.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    for tag in self.recettes[r].tags.iter() {
                                        pastille(ui, tag.nom(), ACCENT);
                                    }
                                });
                            }

                            egui::CollapsingHeader::new("Voir la préparation").show(ui, |ui| {
                                for (n, texte) in liste_etapes.iter().enumerate() {
                                    ui.label(format!("{}. {}", n + 1, texte));
                                }
                            });
                        })
                        .response
                        .rect
                        .height()
                });
                self.hauteurs_recettes.insert(r, rep.inner);
                ui.add_space(6.0);
            }

            if indices.is_empty() {
                let message = if self.recettes.is_empty() {
                    "Aucune recette pour l'instant : clique sur + pour en ajouter."
                } else {
                    "Aucune recette ne correspond à la recherche ou aux filtres."
                };
                ui.label(RichText::new(message).color(TEXTE_DISCRET));
            }
        });

        if let Some(r) = a_ouvrir {
            self.recette_courante = Some(r);
            self.page_precedente = Page::Recettes;
            self.page = Page::Recette;
        } else if let Some(i) = a_modifier {
            self.edition = Some(EtatEdition::depuis(i, &self.recettes[i]));
            self.page_precedente = Page::Recettes;
            self.page = Page::Edition;
        } else if let Some(i) = a_supprimer {
            self.suppression_en_attente = Some(i);
        } else if ajouter {
            self.edition = Some(EtatEdition::nouvelle());
            self.page_precedente = Page::Recettes;
            self.page = Page::Edition;
        }
    }

    // -----------------------------------------------------------------
    //  PAGE : EDITION D'UNE RECETTE (modification ou création)
    // -----------------------------------------------------------------
    pub fn afficher_edition(&mut self, ui: &mut egui::Ui) {
        // On sort le formulaire de `self` pendant l'affichage (évite les conflits d'emprunt)
        let Some(mut e) = self.edition.take() else {
            self.page = Page::Recettes;
            return;
        };
        let mut action = ActionEdition::Rien;

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            let titre = if e.index.is_some() {
                "Modifier la recette"
            } else {
                "Nouvelle recette"
            };
            ui.label(RichText::new(titre).size(26.0).strong());
            ui.add_space(8.0);

            // ---- Informations générales ----
            carte(CARD).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titre_section(ui, "Informations");
                egui::Grid::new("edition_infos")
                    .num_columns(2)
                    .spacing([14.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Nom");
                        ui.add(egui::TextEdit::singleline(&mut e.nom).desired_width(360.0));
                        ui.end_row();

                        ui.label("Nombre de personnes");
                        ui.add(egui::DragValue::new(&mut e.nb_personne).speed(0.1));
                        ui.end_row();

                        ui.label("Temps de préparation");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut e.duree).speed(0.5));
                            ui.label("min");
                        });
                        ui.end_row();
                    });
                e.nb_personne = e.nb_personne.max(1);
                e.duree = e.duree.max(0);
            });
            ui.add_space(10.0);

            // ---- Tags ----
            carte(CARD).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titre_section(ui, "Tags");
                ui.horizontal_wrapped(|ui| {
                    let mut a_retirer: Option<Tag> = None;
                    for &tag in e.tags.iter() {
                        if puce_supprimable(ui, tag.nom(), ACCENT) {
                            a_retirer = Some(tag);
                        }
                    }
                    if let Some(tag) = a_retirer {
                        e.tags.retain(|t| *t != tag);
                    }

                    let disponibles: Vec<Tag> = Tag::TOUS
                        .iter()
                        .copied()
                        .filter(|t| !e.tags.contains(t))
                        .collect();
                    ui.menu_button("+ Tag", |ui| {
                        ui.set_min_width(230.0);
                        if disponibles.is_empty() {
                            ui.label("Tous les tags sont déjà ajoutés.");
                        } else {
                            let mut tag_ajoute: Option<Tag> = None;
                            afficher_liste_tags_coches(
                                ui,
                                "tags_edition_recette",
                                &mut e.recherche_tag,
                                &disponibles,
                                260.0,
                                |ui, tag| {
                                    if ui.button(tag.nom()).clicked() {
                                        tag_ajoute = Some(tag);
                                    }
                                },
                            );
                            if let Some(tag) = tag_ajoute {
                                e.tags.push(tag);
                                e.recherche_tag.clear();
                                ui.close_menu();
                            }
                        }
                    });
                });
            });
            ui.add_space(10.0);

            // ---- Ingrédients ----
            carte(CARD).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titre_section(ui, "Ingrédients");
                ui.label(
                    RichText::new(
                        "Unité facultative (g, ml, cl...). Saisons : aucune sélection = toute l'année.",
                    )
                    .size(12.5)
                    .color(TEXTE_DISCRET),
                );
                ui.add_space(4.0);

                let mut a_supprimer: Option<usize> = None;
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("edition_ingredients")
                        .num_columns(5)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Nom").color(TEXTE_DISCRET));
                            ui.label(RichText::new("Quantité").color(TEXTE_DISCRET));
                            ui.label(RichText::new("Unité").color(TEXTE_DISCRET));
                            ui.label(RichText::new("Saisons").color(TEXTE_DISCRET));
                            ui.label("");
                            ui.end_row();

                            for (i, ligne) in e.ingredients.iter_mut().enumerate() {
                                ui.add_sized(
                                    [260.0, 24.0],
                                    egui::TextEdit::singleline(&mut ligne.nom),
                                );
                                ui.add(egui::DragValue::new(&mut ligne.quantite).speed(1.0));
                                ligne.quantite = ligne.quantite.max(0);
                                ui.add_sized(
                                    [70.0, 24.0],
                                    egui::TextEdit::singleline(&mut ligne.unite),
                                );
                                choix_saisons(ui, &mut ligne.saisons);
                                if ui
                                    .button("🗑")
                                    .on_hover_text("Supprimer cet ingrédient")
                                    .clicked()
                                {
                                    a_supprimer = Some(i);
                                }
                                ui.end_row();
                            }
                        });
                });
                if let Some(i) = a_supprimer {
                    e.ingredients.remove(i);
                }

                ui.add_space(4.0);
                if ui.button("+ Ajouter un ingrédient").clicked() {
                    e.ingredients.push(LigneIngredient::vide());
                }
            });
            ui.add_space(10.0);

            // ---- Préparation ----
            carte(CARD).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titre_section(ui, "Préparation");
                ui.label(
                    RichText::new(
                        "Sépare chaque étape par une ligne vide (sans ligne vide, chaque ligne devient une étape).",
                    )
                    .size(12.5)
                    .color(TEXTE_DISCRET),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::multiline(&mut e.instructions)
                        .desired_rows(12)
                        .desired_width(f32::INFINITY),
                );
            });
            ui.add_space(10.0);

            // ---- Boutons ----
            if let Some(message) = &e.erreur {
                ui.label(RichText::new(message).color(KO));
            }
            ui.horizontal(|ui| {
                let bouton =
                    egui::Button::new(RichText::new("Enregistrer").strong().color(SUR_ACCENT))
                        .fill(ACCENT);
                if ui.add(bouton).clicked() {
                    action = ActionEdition::Enregistrer;
                }
                if ui.button("Annuler").clicked() {
                    action = ActionEdition::Annuler;
                }
            });
            ui.add_space(12.0);
        });

        match action {
            ActionEdition::Rien => self.edition = Some(e),
            ActionEdition::Annuler => self.page = Page::Recettes,
            ActionEdition::Enregistrer => match e.valider() {
                Ok(()) => {
                    self.appliquer_edition(&e);
                    self.page = Page::Recettes;
                }
                Err(message) => {
                    e.erreur = Some(message);
                    self.edition = Some(e);
                }
            },
        }
    }

    /// Applique le formulaire : modifie la recette existante ou en ajoute une, puis sauvegarde
    fn appliquer_edition(&mut self, e: &EtatEdition) {
        let nom = e.nom.trim().to_string();
        let instructions = e.instructions.trim().to_string();
        let ingredients = e.liste_ingredients();

        match e.index {
            Some(i) if i < self.recettes.len() => {
                let r = &mut self.recettes[i];
                r.name = nom;
                r.nbPersonne = e.nb_personne;
                r.duree = e.duree;
                r.ingredients = ingredients;
                r.recette = instructions;
                r.tags = e.tags.clone();
            }
            _ => self.recettes.push(Recette {
                name: nom,
                nbPersonne: e.nb_personne,
                duree: e.duree,
                ingredients,
                recette: instructions,
                activable: true,
                est_reste: false,
                tags: e.tags.clone(),
            }),
        }
        self.cache_recettes.clear();
        self.sauvegarder_recettes();
    }

    pub fn sauvegarder_recettes(&self) {
        if let Err(e) = sauvegarder_recettes("recettes.json", &self.recettes) {
            eprintln!("[ERREUR] Sauvegarde des recettes impossible : {}", e);
        }
    }
}
