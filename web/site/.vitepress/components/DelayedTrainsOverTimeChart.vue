<script setup>
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import Chart from "chart.js/auto";
import csvCategory from "../../../../data/analyzed/delayed_trains_per_day_category.csv?raw";
import csvCategorySimple from "../../../../data/analyzed/delayed_trains_per_day_category_simple.csv?raw";
import csvCommuterLine from "../../../../data/analyzed/delayed_trains_per_day_commuter_line.csv?raw";
import csvType from "../../../../data/analyzed/delayed_trains_per_day_type.csv?raw";
import {
  getDelayBreakdownOptions,
  parseDelayedTrainsCsv,
  toDelayOverTimeChartData,
} from "../utils/delayed-trains-data.js";

const canvas = ref(null);
const selectedPeriod = ref("month");
const selectedBreakdown = ref("category");
const selectedCategory = ref(null);
const periods = [
  {label: "Year", value: "year"},
  {label: "Month", value: "month"},
  {label: "Day", value: "day"},
];
const sources = [
  {label: "Type", value: "type", csv: csvType},
  {label: "Category", value: "category", csv: csvCategory},
  {label: "Category simple", value: "category_simple", csv: csvCategorySimple},
  {label: "Commuter line", value: "commuter_line", csv: csvCommuterLine},
].map((source) => ({...source, rows: parseDelayedTrainsCsv(source.csv)}));
const selectedSource = computed(() => sources.find((source) => source.value === selectedBreakdown.value));
const categories = computed(() => getDelayBreakdownOptions(selectedSource.value.rows));
const chartColors = ["#5b8db8", "#f39c4a", "#70ad67", "#d05d58", "#a586bf", "#98786f"];
let chart;

function getChartData() {
  const data = toDelayOverTimeChartData(selectedSource.value.rows, selectedPeriod.value, selectedCategory.value);
  data.datasets.forEach((dataset, index) => {
    dataset.borderColor = chartColors[index % chartColors.length];
    dataset.backgroundColor = dataset.borderColor;
    dataset.borderWidth = 2;
    dataset.pointRadius = 0;
    dataset.pointHoverRadius = 4;
    dataset.tension = 0.2;
    dataset.spanGaps = false;
  });
  return data;
}

function updateChart() {
  if (chart) {
    chart.data = getChartData();
    chart.update();
  }
}

function setPeriod(period) {
  selectedPeriod.value = period;
  updateChart();
}

function setBreakdown(breakdown) {
  selectedBreakdown.value = breakdown;
  if (!categories.value.includes(selectedCategory.value)) selectedCategory.value = null;
  updateChart();
}

function setCategory(category) {
  selectedCategory.value = category;
  updateChart();
}

onMounted(() => {
  chart = new Chart(canvas.value, {
    type: "line",
    data: getChartData(),
    options: {
      responsive: true,
      maintainAspectRatio: false,
      interaction: {mode: "index", intersect: false},
      plugins: {
        legend: {
          position: "top",
          align: "end",
          labels: {usePointStyle: true, padding: 16, color: "#31453b", font: {family: "inherit", size: 12}},
        },
        tooltip: {
          backgroundColor: "#123b2b",
          titleFont: {family: "inherit", size: 13, weight: "600"},
          bodyFont: {family: "inherit", size: 12},
          padding: 12,
          callbacks: {label: (item) => `${item.dataset.label}: ${item.parsed.y.toFixed(1)}%`},
        },
      },
      scales: {
        x: {
          grid: {display: false},
          border: {display: false},
          ticks: {color: "#64766b", maxRotation: 25, minRotation: 0, autoSkip: true, maxTicksLimit: 12},
        },
        y: {
          beginAtZero: true,
          max: 100,
          grid: {color: "#dfe5df", borderDash: [4, 4]},
          border: {display: false},
          ticks: {color: "#64766b", padding: 8, stepSize: 10, callback: (value) => `${value}%`},
          title: {display: true, text: "Share of trains", color: "#31453b", font: {family: "inherit"}},
        },
      },
    },
  });
});

onBeforeUnmount(() => {
  chart?.destroy();
});
</script>

<template>
  <div class="train-chart-wrapper delayed-trains-over-time-chart">
    <h2>Train delays over time</h2>
    <p class="train-chart__description">Train delays over time in different on-time performance categories, either for all groups or for a selected group.</p>
    <div class="train-chart">
      <div class="train-chart__toolbar">
        <div class="train-chart__control-group" role="group" aria-label="Time period">
          <button
              v-for="period in periods"
              :key="period.value"
              type="button"
              :aria-pressed="selectedPeriod === period.value"
              @click="setPeriod(period.value)"
          >
            {{ period.label }}
          </button>
        </div>
        <div class="train-chart__control-group-wrapper">
          <div class="train-chart__control-group train-chart__control-group--data" role="group"
               aria-label="Data breakdown">
            <button
                v-for="source in sources"
                :key="source.value"
                type="button"
                :aria-pressed="selectedBreakdown === source.value"
                @click="setBreakdown(source.value)"
            >
              {{ source.label }}
            </button>
          </div>
          <select
              class="train-chart__period-select"
              aria-label="Select category"
              :value="selectedCategory ?? ''"
              @change="setCategory($event.target.value || null)"
          >
            <option value="">All</option>
            <option v-for="category in categories" :key="category" :value="category">{{ category }}</option>
          </select>
        </div>
      </div>
      <div class="train-chart__canvas">
        <canvas ref="canvas" role="img" aria-label="Line chart of train delay ranges over time"></canvas>
      </div>
    </div>
  </div>
</template>