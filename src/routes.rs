use askama::Template;
use crate::filters;
use crate::models::{Recipe, RecipeSummary};

const DURATION_MAX: u32 = 255;
const RECENT: usize = 8;

struct InstructionStep { num: usize, text: String }
struct InstructionSectionDisplay { title: String, steps: Vec<InstructionStep> }

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    recent: Vec<RecipeSummary>,
    total_recipes: usize,
    first_year: u32,
    categories: Vec<CategoryTile>,
}

struct CategoryTile { slug: &'static str, count: usize }

#[derive(Template)]
#[template(path = "recipes.html")]
struct RecipesTemplate {
    recipes: Vec<RecipeSummary>,
    search: String,
    filter_duration: u32,
    filter_favorite: bool,
}

#[derive(Template)]
#[template(path = "recipe.html")]
struct RecipeTemplate {
    recipe: Recipe,
    instruction_sections: Vec<InstructionSectionDisplay>,
}

#[derive(Template)] #[template(path = "about.html")] struct AboutTemplate {}
#[derive(Template)] #[template(path = "image.html")] struct ImageTemplate {}
#[derive(Template)] #[template(path = "404.html")]   struct NotFoundTemplate {}

pub fn home(recipes: &[Recipe]) -> askama::Result<String> {
    HomeTemplate {
        total_recipes: recipes.len(),
        categories: ["dinner", "baking", "drink", "dessert"].into_iter().filter_map(|slug| {
            let count = recipes.iter().filter(|r| r.category == slug).count();
            (count > 0).then_some(CategoryTile { slug, count })
        }).collect(),
        first_year: recipes.iter().filter_map(|r| r.date_created.get(..4)?.parse().ok()).min().unwrap_or(0),
        recent: recipes.iter().take(RECENT).map(|r| r.to_summary()).collect(),
    }.render()
}

pub fn recipes_page(recipes: &[Recipe]) -> askama::Result<String> {
    RecipesTemplate {
        recipes: recipes.iter().map(|r| r.to_summary()).collect(),
        search: String::new(),
        filter_duration: DURATION_MAX,
        filter_favorite: false,
    }.render()
}

pub fn recipe_page(recipe: &Recipe) -> askama::Result<String> {
    let mut num = 0usize;
    let instruction_sections = recipe.instructions.iter().map(|s| InstructionSectionDisplay {
        title: s.title.clone(),
        steps: s.steps.iter().map(|step| { num += 1; InstructionStep { num, text: step.clone() } }).collect(),
    }).collect();
    RecipeTemplate { recipe: recipe.clone(), instruction_sections }.render()
}

pub fn about_page() -> askama::Result<String> { AboutTemplate {}.render() }
pub fn image_page() -> askama::Result<String> { ImageTemplate {}.render() }
pub fn not_found() -> askama::Result<String> { NotFoundTemplate {}.render() }
