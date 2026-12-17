<div align="center">

<img src="static/images/logo/logo.svg" alt="Herbarium logo" width="80" height="80" />

<h1>Herbarium</h1>

<p>
  <sub><code>/hərˈbɛːriəm/</code> &nbsp;·&nbsp; <i>her-BAIR-ee-um</i>. A curated collection of pressed, preserved plant specimens kept for reference,<br/>
  just as this keeps your recipes pressed flat and ready to pull out whenever you cook.</sub>
</p>

<p>
  <b>A self-hosted recipe website.</b><br/>
  Your recipes, written in plain <a href="https://cooklang.org/">Cooklang</a> and served as a fast, read-only site.
</p>

<p>
  <img src="https://img.shields.io/badge/Rust-599459?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Axum-599459?style=flat-square&logoColor=white" alt="Axum" />
  <img src="https://img.shields.io/badge/Askama-599459?style=flat-square&logoColor=white" alt="Askama" />
  <img src="https://img.shields.io/badge/Tailwind_CSS-599459?style=flat-square&logo=tailwindcss&logoColor=white" alt="Tailwind CSS" />
  <img src="https://img.shields.io/badge/Cloudflare-599459?style=flat-square&logo=cloudflare&logoColor=white" alt="Cloudflare" />
  <img src="https://img.shields.io/badge/Docker-599459?style=flat-square&logo=docker&logoColor=white" alt="Docker" />
  <img src="https://img.shields.io/badge/Cooklang-599459?style=flat-square&logoColor=white" alt="Cooklang" />
</p>

</div>

---

### ✨ Features

- **Find a recipe fast.** Browse everything you've got or search straight for the dish you're after, and narrow things down by category when you're only in the mood for, say, dessert.
- **Cook from a clean page.** Every recipe gets its own page laid out with the ingredients, the step-by-step method, and its cover image.
- **Write recipes the simple way.** Recipes are plain Cooklang text files, so they're easy to write, version, and read with no database to wrangle.
- **It keeps itself fresh.** Push a recipe to the private recipes repo and a GitHub Action rebuilds and redeploys the site.
- **Easy on the eyes.** Flip between light and dark whenever the kitchen lighting calls for it.
- **Just static files.** The whole site is rendered ahead of time, then served by a Cloudflare Worker or by Caddy in a Docker container.

### 🔨 Build
Herbarium expects the recipes repo checked out next to it, at `../herbarium-recipes`. Build the CSS and render every published recipe into `dist/`:

~~~
bun install
bun run build
~~~

Recipes with `published: false` get no page and no cover in `dist/`.

### ☁️ Deploy to Cloudflare
The recipes repo deploys on every push with `.github/workflows/deploy.yml`, and again each night so the "Ny" badge on recipes newer than 30 days drops off on time. It needs two repository secrets: `CLOUDFLARE_API_TOKEN`, a token with only the Workers Scripts: Edit permission, and `CLOUDFLARE_ACCOUNT_ID`. After changing Herbarium itself, run the workflow by hand from the Actions tab.

To deploy from your own machine instead:

~~~
bun run deploy
~~~

The `workers.dev` address is turned off in `wrangler.jsonc`, so the first time, add your domain to the herbarium Worker in the Cloudflare dashboard, under Settings, Domains & Routes.

### 🐳 Install with Docker
With the recipes repo at `../herbarium-recipes`, build and start the container:

~~~
docker compose up --build -d
~~~

Then go to [http://localhost:3000](http://localhost:3000). Rebuild to pick up new recipes.

### 📖 Recipes
Recipes are `.cook` files in a private GitHub repo, one folder per recipe with a `recipe.cook` and a `cover.webp`. See the [Cooklang spec](https://cooklang.org/docs/spec/) for the file format.

### ℹ️ Information
Change `static/robots.txt` based on your use case.

For the hero section image, replace `static/images/heroSection.webp` with your own image.
