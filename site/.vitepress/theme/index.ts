import DefaultTheme from "vitepress/theme";
import TrainChart from "../components/TrainChart.vue";
import "./style.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("TrainChart", TrainChart);
  },
};