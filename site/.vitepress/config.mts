import { defineConfig } from "vitepress";

export default defineConfig({
  title: "Finnish Train Traffic",
  description: "Explore daily, monthly, and yearly Finnish train traffic data.",
  base: process.env.VITEPRESS_BASE || "/",
  appearance: false,
});