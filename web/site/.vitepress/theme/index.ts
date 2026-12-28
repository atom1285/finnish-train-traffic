import DefaultTheme from "vitepress/theme";
import DelayStatisticsChart from "../components/DelayStatisticsChart.vue";
import DelayedTrainsChart from "../components/DelayedTrainsChart.vue";
import DelayedTrainsOverTimeChart from "../components/DelayedTrainsOverTimeChart.vue";
import TrainsPerDayChart from "../components/TrainsPerDayChart.vue";
import TrainsAverageMedianPerDayChart from "../components/TrainsAverageMedianPerDayChart.vue";
import "./style.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("DelayStatisticsChart", DelayStatisticsChart);
    app.component("DelayedTrainsChart", DelayedTrainsChart);
    app.component("DelayedTrainsOverTimeChart", DelayedTrainsOverTimeChart);
    app.component("TrainsPerDayChart", TrainsPerDayChart);
    app.component("TrainsAverageMedianPerDayChart", TrainsAverageMedianPerDayChart);
  },
};