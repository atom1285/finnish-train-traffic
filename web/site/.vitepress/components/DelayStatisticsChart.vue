<script setup>
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import Chart from "chart.js/auto";
import dayCategory from "../../../../data/analyzed/delay_per_day_category.csv?raw";
import dayCategorySimple from "../../../../data/analyzed/delay_per_day_category_simple.csv?raw";
import dayCommuterLine from "../../../../data/analyzed/delay_per_day_commuter_line.csv?raw";
import dayType from "../../../../data/analyzed/delay_per_day_type.csv?raw";
import monthCategory from "../../../../data/analyzed/delay_per_month_category.csv?raw";
import monthCategorySimple from "../../../../data/analyzed/delay_per_month_category_simple.csv?raw";
import monthCommuterLine from "../../../../data/analyzed/delay_per_month_commuter_line.csv?raw";
import monthType from "../../../../data/analyzed/delay_per_month_type.csv?raw";
import yearCategory from "../../../../data/analyzed/delay_per_year_category.csv?raw";
import yearCategorySimple from "../../../../data/analyzed/delay_per_year_category_simple.csv?raw";
import yearCommuterLine from "../../../../data/analyzed/delay_per_year_commuter_line.csv?raw";
import yearType from "../../../../data/analyzed/delay_per_year_type.csv?raw";
import {parseDelayStatisticsCsv, toDelayStatisticsChartData} from "../utils/delay-statistics-data.js";

const canvas = ref(null);
const selectedPeriod = ref("month");
const selectedBreakdown = ref("category");
const selectedMode = ref("average_median");
const selectedVariant = ref("default");
const periods = [
  {label: "Year", value: "year"},
  {label: "Month", value: "month"},
  {label: "Day", value: "day"},
];
const modes = [
  {label: "Total", value: "total"},
  {label: "Average + median", value: "average_median"},
];
const variants = [
  {label: "Default", value: "default"},
  {label: "Non-negative", value: "non_negative"},
  {label: "Non-on-time", value: "non_on_time"},
];
const sources = [
  {
    label: "Type",
    value: "type",
    rows: {
      year: parseDelayStatisticsCsv(yearType),
      month: parseDelayStatisticsCsv(monthType),
      day: parseDelayStatisticsCsv(dayType),
    },
  },
  {
    label: "Category",
    value: "category",
    rows: {
      year: parseDelayStatisticsCsv(yearCategory),
      month: parseDelayStatisticsCsv(monthCategory),
      day: parseDelayStatisticsCsv(dayCategory),
    },
  },
  {
    label: "Category simple",
    value: "category_simple",
    rows: {
      year: parseDelayStatisticsCsv(yearCategorySimple),
      month: parseDelayStatisticsCsv(monthCategorySimple),
      day: parseDelayStatisticsCsv(dayCategorySimple),
    },
  },
  {
    label: "Commuter line",
    value: "commuter_line",
    rows: {
      year: parseDelayStatisticsCsv(yearCommuterLine),
      month: parseDelayStatisticsCsv(monthCommuterLine),
      day: parseDelayStatisticsCsv(dayCommuterLine),
    },
  },
];
const selectedSource = computed(() => sources.find((source) => source.value === selectedBreakdown.value));
const chartColors = ["#087a50", "#e2733b", "#2878a5", "#b44b68", "#bd8b16", "#7156a5", "#33877c", "#765c45"];
let chart;

function getChartData() {
  const data = toDelayStatisticsChartData(
    selectedSource.value.rows[selectedPeriod.value],
    selectedPeriod.value,
    selectedMode.value,
    selectedVariant.value,
  );
  const categories = [...new Set(data.datasets.map((dataset) => dataset.category))];
  data.datasets.forEach((dataset) => {
    const categoryIndex = categories.indexOf(dataset.category);
    dataset.borderColor = chartColors[categoryIndex % chartColors.length];
    dataset.backgroundColor = dataset.borderColor;
    dataset.borderWidth = 2;
    dataset.borderDash = dataset.statistic.startsWith("median") ? [6, 4] : [];
    dataset.pointStyle = dataset.statistic.startsWith("median") ? "rectRot" : "circle";
    dataset.pointRadius = selectedPeriod.value === "day" ? 0 : 2;
    dataset.pointHoverRadius = 5;
    dataset.tension = 0.2;
    dataset.spanGaps = false;
  });
  return data;
}

function updateChart() {
  if (!chart) return;
  chart.data = getChartData();
  chart.options.scales.y.title.text = selectedMode.value === "total" ? "Total delay (minutes)" : "Delay per train (minutes)";
  chart.update();
}

function setPeriod(period) {
  selectedPeriod.value = period;
  updateChart();
}

function setBreakdown(breakdown) {
  selectedBreakdown.value = breakdown;
  updateChart();
}

function setMode(mode) {
  selectedMode.value = mode;
  updateChart();
}

function setVariant(variant) {
  selectedVariant.value = variant;
  updateChart();
}

onMounted(() => {
  chart = new Chart(canvas.value, {
    type: "line",
    data: getChartData(),
    options: {
      responsive: true,
      maintainAspectRatio: false,
      interaction: {mode: "nearest", intersect: false},
      plugins: {
        legend: {
          position: "bottom",
          labels: {usePointStyle: true, padding: 16, color: "#31453b", font: {family: "inherit", size: 12}},
        },
        tooltip: {
          backgroundColor: "#123b2b",
          titleFont: {family: "inherit", size: 13, weight: "600"},
          bodyFont: {family: "inherit", size: 12},
          padding: 12,
          callbacks: {label: (item) => `${item.dataset.label}: ${item.parsed.y} min`},
        },
      },
      scales: {
        x: {
          grid: {display: false},
          border: {display: false},
          ticks: {color: "#64766b", maxRotation: 25, minRotation: 0, autoSkip: true, maxTicksLimit: 12},
        },
        y: {
          grid: {color: "#dfe5df", borderDash: [4, 4]},
          border: {display: false},
          ticks: {color: "#64766b", padding: 8},
          title: {
            display: true,
            text: "Delay per train (minutes)",
            color: "#31453b",
            font: {family: "inherit"},
          },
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
    <h2>Train delay statistics over time</h2>
    <p class="train-chart__description">Train delays over time in shows as the average and median numbers or the total number for each group in different time periods.</p>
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
        <div class="train-chart__control-group train-chart__control-group--data" role="group" aria-label="Data breakdown">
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
        <div class="train-chart__control-group" role="group" aria-label="Statistic view">
          <button
            v-for="mode in modes"
            :key="mode.value"
            type="button"
            :aria-pressed="selectedMode === mode.value"
            @click="setMode(mode.value)"
          >
            {{ mode.label }}
          </button>
        </div>
        <div v-if="selectedMode === 'average_median'" class="train-chart__control-group" role="group" aria-label="Delay calculation">
          <button
            v-for="variant in variants"
            :key="variant.value"
            type="button"
            :aria-pressed="selectedVariant === variant.value"
            @click="setVariant(variant.value)"
          >
            {{ variant.label }}
          </button>
        </div>
      </div>
      <p v-if="selectedMode === 'average_median'">Non-negative excludes delays below 0 minutes; non-on-time excludes delays of 5 minutes or less.</p>
      <div class="train-chart__canvas">
        <canvas ref="canvas" role="img" aria-label="Line chart of total, average, and median train delays over time"></canvas>
      </div>
    </div>
  </div>
</template>