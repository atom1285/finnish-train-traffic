import DefaultTheme from "vitepress/theme";
import TrainsPerDayChart from "../components/TrainsPerDayChart.vue";
import TrainsAverageMedianPerDayChart from "../components/TrainsAverageMedianPerDayChart.vue";
import "./style.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("TrainsPerDayChart", TrainsPerDayChart);
    app.component("TrainsAverageMedianPerDayChart", TrainsAverageMedianPerDayChart);
  },
};