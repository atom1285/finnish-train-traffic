# Train data presentation

A small Vue-powered static site built with VitePress and Chart.js.

## Requirements

- Node.js 20 or newer
- npm

## Develop

Install the dependencies and start VitePress’ development server:

```sh
npm install
npm run dev
```

Open the local URL printed by VitePress (usually [http://localhost:5173](http://localhost:5173)). The development server supports hot reload.

## Data

The chart reads `data-src/data/analyzed/trains_per_day_category_simple.csv`. Its first three columns represent a date, category, and numeric value; the header names are read from the CSV. Use the buttons above the chart to view daily values or summed monthly and yearly totals. Periods with partial data show totals for the dates present in the file.

## Build and preview

```sh
npm run build
npm run preview
```

The static site is generated in `site/.vitepress/dist`. `npm run preview` serves that production build locally.

## GitHub Pages

The repository includes a GitHub Actions workflow at `.github/workflows/deploy.yml`. In the repository settings, set **Pages → Build and deployment → Source** to **GitHub Actions**. Each push to `main` builds the site with the repository subpath and deploys it to Pages. For a user/organization site or a custom domain deployed at the domain root, set `VITEPRESS_BASE=/` in the workflow build step instead.

For a local build at a custom path, set `VITEPRESS_BASE` to the required base URL, including leading and trailing slashes:

```sh
VITEPRESS_BASE=/my-project/ npm run build
```
