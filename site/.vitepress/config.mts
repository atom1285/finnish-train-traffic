import { defineConfig } from "vitepress";

export default defineConfig({
  title: "Train Data Presentation",
  description: "An interactive presentation of train data.",
  base: process.env.VITEPRESS_BASE || "/",
});