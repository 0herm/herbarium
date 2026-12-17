mod filters;
mod models;
mod parser;
mod routes;

use std::error::Error;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, recipes_dir, out] = args.as_slice() else {
        return Err("usage: herbarium <recipes-dir> <out-dir>".into());
    };
    let (recipes_dir, out) = (Path::new(recipes_dir), Path::new(out));

    let mut recipes: Vec<_> = parser::load_all_recipes(recipes_dir)?
        .into_iter()
        .filter(|r| r.published)
        .collect();
    if recipes.is_empty() {
        return Err(format!("no published recipes in {}", recipes_dir.display()).into());
    }
    recipes.sort_by(|a, b| b.date_created.cmp(&a.date_created));
    for r in &mut recipes {
        r.has_cover = recipes_dir.join(&r.id).join("cover.webp").is_file();
    }

    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    copy_dir(Path::new("static"), out)?;
    fs::remove_file(out.join("input.css"))?;
    fs::create_dir_all(out.join("recipe"))?;
    fs::create_dir_all(out.join("covers"))?;

    fs::write(out.join("index.html"), routes::home(&recipes)?)?;
    fs::write(out.join("recipes.html"), routes::recipes_page(&recipes)?)?;
    fs::write(out.join("about.html"), routes::about_page()?)?;
    fs::write(out.join("image.html"), routes::image_page()?)?;
    fs::write(out.join("404.html"), routes::not_found()?)?;

    for recipe in &recipes {
        fs::write(out.join("recipe").join(format!("{}.html", recipe.id)), routes::recipe_page(recipe)?)?;
        if recipe.has_cover {
            fs::copy(recipes_dir.join(&recipe.id).join("cover.webp"), out.join("covers").join(format!("{}.webp", recipe.id)))?;
        }
    }

    println!("built {} recipes into {}", recipes.len(), out.display());
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
