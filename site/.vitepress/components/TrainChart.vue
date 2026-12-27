<script setup>
import { onBeforeUnmount, onMounted, ref } from "vue";
import Chart from "chart.js/auto";
import csv from "../../../data-src/data/analyzed/trains_per_day_category_simple.csv?raw";
import { parseTrainCsv, toChartData } from "../utils/train-data.js";

const canvas = ref(null);
const selectedPeriod = ref("month");
const periods = [
  { label: "Year", value: "year" },
  { label: "Month", value: "month" },
  { label: "Day", value: "day" },
];
let chart;
let points;
let data;

function setPeriod(period) {
  selectedPeriod.value = period;
  data = toChartData(points, period);
  chart.data = data;
  chart.update();
}

onMounted(() => {
  points = parseTrainCsv(csv);
  data = toChartData(points, selectedPeriod.value);
  chart = new Chart(canvas.value, {
    type: "line",
    data,
    options: {
      responsive: true,
      maintainAspectRatio: false,
      parsing: false,
      interaction: { mode: "nearest", intersect: false },
      plugins: {
        legend: { position: "bottom", labels: { usePointStyle: true, padding: 20 } },
        decimation: { enabled: true, algorithm: "lttb", threshold: 200, samples: 200 },
        tooltip: {
          callbacks: {
            title: (items) => data.labels[Math.round(items[0].parsed.x)] ?? "",
          },
        },
      },
      scales: {
        x: {
          type: "linear",
          grid: { display: false },
          ticks: { callback: (value) => data.labels[Math.round(Number(value))] ?? "" },
        },
        y: { beginAtZero: true },
      },
    },
  });
});

onBeforeUnmount(() => {
  chart?.destroy();
});
</script>

<template>
  <div class="train-chart">
    <div class="train-chart__controls" role="group" aria-label="Data period">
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
    <div class="train-chart__canvas">
      <canvas ref="canvas" aria-label="Train data chart" role="img"></canvas>
    </div>
  </div>
</template>