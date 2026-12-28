<script setup>
import {onBeforeUnmount, onMounted, ref} from "vue";
import Chart from "chart.js/auto";
import csvCategory from "../../../../data/analyzed/average_median_trains_per_day_category.csv?raw";
import csvCategorySimple from "../../../../data/analyzed/average_median_trains_per_day_category_simple.csv?raw";
import csvType from "../../../../data/analyzed/average_median_trains_per_day_type.csv?raw";
import csvCommuterLine from "../../../../data/analyzed/average_median_trains_per_day_commuter_line.csv?raw";
import dailyCsvCategory from "../../../../data/analyzed/trains_per_day_category.csv?raw";
import dailyCsvCategorySimple from "../../../../data/analyzed/trains_per_day_category_simple.csv?raw";
import dailyCsvType from "../../../../data/analyzed/trains_per_day_type.csv?raw";
import dailyCsvCommuterLine from "../../../../data/analyzed/trains_per_day_commuter_line.csv?raw";
import {parseDailyTrainCsv, parseTrainCsv, toChartData} from "../utils/average-median-trains-per-day-data.js";

const canvas = ref(null);
const selectedPeriod = ref("month");
const selectedKeyIdentifier = ref('category');
const periods = [
  {label: "Year", value: "year"},
  {label: "Month", value: "month"},
];
const keyIdentifiers = [
  {label: 'Type', value: 'type', csv: csvType, dailyCsv: dailyCsvType},
  {label: 'Category', value: 'category', csv: csvCategory, dailyCsv: dailyCsvCategory},
  {label: 'Category Simple', value: 'category_simple', csv: csvCategorySimple, dailyCsv: dailyCsvCategorySimple},
  {label: 'Commuter Line', value: 'commuter_line', csv: csvCommuterLine, dailyCsv: dailyCsvCommuterLine},
];
const chartColors = ["#087a50", "#e2733b", "#2878a5", "#b44b68", "#bd8b16", "#7156a5", "#33877c", "#765c45"];
let chart;
let points;
let dailyPoints;
let data;

function getSelectedData() {
  return keyIdentifiers.find((keyIdentifier) => keyIdentifier.value === selectedKeyIdentifier.value);
}

function getChartData() {
  const chartData = toChartData(points, selectedPeriod.value, dailyPoints);
  chartData.datasets.forEach((dataset, index) => {
    dataset.borderColor = chartColors[Math.floor(index / 2) % chartColors.length];
    dataset.backgroundColor = dataset.borderColor;
  });
  return chartData;
}

function reRenderChart() {
  const selectedData = getSelectedData();
  points = parseTrainCsv(selectedData.csv);
  dailyPoints = parseDailyTrainCsv(selectedData.dailyCsv);
  data = getChartData();
  chart.data = data;
  chart.update();
}

function setPeriod(period) {
  selectedPeriod.value = period;
  reRenderChart()
}

function setKeyIdentifier(keyIdentifier) {
  selectedKeyIdentifier.value = keyIdentifier;
  reRenderChart()
}

onMounted(() => {
  const selectedData = getSelectedData();
  points = parseTrainCsv(selectedData.csv);
  dailyPoints = parseDailyTrainCsv(selectedData.dailyCsv);
  data = getChartData();
  chart = new Chart(canvas.value, {
    type: "line",
    data,
    options: {
      responsive: true,
      maintainAspectRatio: false,
      parsing: false,
      interaction: {mode: "nearest", intersect: false},
      plugins: {
        legend: {
          position: "bottom",
          labels: {usePointStyle: true, padding: 20, color: "#31453b", font: {family: "inherit", size: 12}},
        },
        decimation: {enabled: true, algorithm: "lttb", threshold: 200, samples: 200},
        tooltip: {
          backgroundColor: "#123b2b",
          titleFont: {family: "inherit", size: 13, weight: "600"},
          bodyFont: {family: "inherit", size: 12},
          padding: 12,
          callbacks: {
            title: (items) => data.labels[Math.round(items[0].parsed.x)] ?? "",
          },
        },
      },
      scales: {
        x: {
          type: "linear",
          grid: {display: false},
          border: {display: false},
          ticks: {color: "#64766b", maxRotation: 0, callback: (value) => data.labels[Math.round(Number(value))] ?? ""},
        },
        y: {
          beginAtZero: true,
          grid: {color: "#e9eee9"},
          border: {display: false, dash: [4, 4]},
          ticks: {color: "#64766b", padding: 8},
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
  <div class="train-chart-wrapper">
    <h2> Average and median number of trains per day</h2>
    <p class="train-chart__description">The average and median number of trains of each group in different time periods.</p>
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
        <div class="train-chart__control-group train-chart__control-group--data" role="group"
             aria-label="Data breakdown">
          <button
              v-for="keyIdentifier in keyIdentifiers"
              :key="keyIdentifier.value"
              type="button"
              :aria-pressed="selectedKeyIdentifier === keyIdentifier.value"
              @click="setKeyIdentifier(keyIdentifier.value)"
          >
            {{ keyIdentifier.label }}
          </button>
        </div>
      </div>
      <div class="train-chart__canvas">
        <canvas ref="canvas" role="img"></canvas>
      </div>
    </div>
  </div>
</template>