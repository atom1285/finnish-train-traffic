<script setup>
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import Chart from "chart.js/auto";
import csvDayCategory from "../../../../data/analyzed/delayed_trains_per_day_category.csv?raw";
import csvDayCategorySimple from "../../../../data/analyzed/delayed_trains_per_day_category_simple.csv?raw";
import csvDayCommuterLine from "../../../../data/analyzed/delayed_trains_per_day_commuter_line.csv?raw";
import csvDayType from "../../../../data/analyzed/delayed_trains_per_day_type.csv?raw";
import csvMonthCategory from "../../../../data/analyzed/delayed_trains_per_month_category.csv?raw";
import csvMonthCategorySimple from "../../../../data/analyzed/delayed_trains_per_month_category_simple.csv?raw";
import csvMonthCommuterLine from "../../../../data/analyzed/delayed_trains_per_month_commuter_line.csv?raw";
import csvMonthType from "../../../../data/analyzed/delayed_trains_per_month_type.csv?raw";
import csvYearCategory from "../../../../data/analyzed/delayed_trains_per_year_category.csv?raw";
import csvYearCategorySimple from "../../../../data/analyzed/delayed_trains_per_year_category_simple.csv?raw";
import csvYearCommuterLine from "../../../../data/analyzed/delayed_trains_per_year_commuter_line.csv?raw";
import csvYearType from "../../../../data/analyzed/delayed_trains_per_year_type.csv?raw";
import {getDelayPeriodOptions, parseDelayedTrainsCsv, toDelayChartData} from "../utils/delayed-trains-data.js";

const canvas = ref(null);
const selectedPeriod = ref("year");
const selectedBreakdown = ref("category");
const periods = [
  {label: "Year", value: "year"},
  {label: "Month", value: "month"},
  {label: "Day", value: "day"},
];
const chartColors = ["#5b8db8", "#f39c4a", "#70ad67", "#d05d58", "#a586bf", "#98786f", "#4e9b9b", "#d5a928"];
const sources = [
  {
    label: "Type",
    value: "type",
    files: {day: csvDayType, month: csvMonthType, year: csvYearType},
  },
  {
    label: "Category",
    value: "category",
    files: {day: csvDayCategory, month: csvMonthCategory, year: csvYearCategory},
  },
  {
    label: "Category simple",
    value: "category_simple",
    files: {day: csvDayCategorySimple, month: csvMonthCategorySimple, year: csvYearCategorySimple},
  },
  {
    label: "Commuter line",
    value: "commuter_line",
    files: {day: csvDayCommuterLine, month: csvMonthCommuterLine, year: csvYearCommuterLine},
  },
].map((source) => ({
  ...source,
  rows: Object.fromEntries(Object.entries(source.files).map(([period, csv]) => [period, parseDelayedTrainsCsv(csv)])),
}));
const selectedSource = computed(() => sources.find((source) => source.value === selectedBreakdown.value));
const availablePeriods = computed(() => getDelayPeriodOptions(
    selectedSource.value.rows[selectedPeriod.value],
    selectedPeriod.value,
));
const selectedDate = ref(availablePeriods.value.at(-1));
let chart;

function getChartData() {
  const chartData = toDelayChartData(
      selectedSource.value.rows.day,
      selectedPeriod.value,
      selectedDate.value,
  );
  chartData.datasets.forEach((dataset, index) => {
    dataset.backgroundColor = chartColors[index % chartColors.length];
    dataset.borderColor = dataset.backgroundColor;
  });
  return chartData;
}

function updateChart() {
  if (chart) {
    chart.data = getChartData();
    chart.update();
  }
}

function keepDateAvailable() {
  if (!availablePeriods.value.includes(selectedDate.value)) {
    selectedDate.value = availablePeriods.value.at(-1);
  }
}

function setPeriod(period) {
  selectedPeriod.value = period;
  keepDateAvailable();
  updateChart();
}

function setBreakdown(breakdown) {
  selectedBreakdown.value = breakdown;
  keepDateAvailable();
  updateChart();
}

function setDate(date) {
  selectedDate.value = date;
  updateChart();
}

onMounted(() => {
  chart = new Chart(canvas.value, {
    type: "bar",
    data: getChartData(),
    options: {
      responsive: true,
      maintainAspectRatio: false,
      plugins: {
        legend: {
          position: "top",
          align: "end",
          labels: {boxWidth: 14, padding: 16, color: "#31453b", font: {family: "inherit", size: 12}},
        },
        tooltip: {
          backgroundColor: "#123b2b",
          titleFont: {family: "inherit", size: 13, weight: "600"},
          bodyFont: {family: "inherit", size: 12},
          padding: 12,
          callbacks: {
            label: (item) => `${item.dataset.label}: ${item.parsed.y.toFixed(1)}%`,
          },
        },
      },
      scales: {
        x: {
          grid: {display: false},
          border: {display: false},
          ticks: {color: "#64766b", maxRotation: 25, minRotation: 0},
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
  <div class="train-chart-wrapper delayed-trains-chart">
    <h2>Distribution of train delays</h2>
    <p class="train-chart__description">Distribution of train delays in different on-time performance categories for each group for only time one time period (that is selected).</p>
    <div class="train-chart">
      <div class="train-chart__toolbar">
        <div class="train-chart__control-group-wrapper">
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
          <select
              class="train-chart__period-select"
              aria-label="Select date"
              :value="selectedDate"
              @change="setDate($event.target.value)"
          >
            <option v-for="date in availablePeriods" :key="date" :value="date">{{ date }}</option>
          </select>
        </div>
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
      </div>
      <div class="train-chart__canvas">
        <canvas ref="canvas" role="img" aria-label="Grouped bar chart of train delays by delay range"></canvas>
      </div>
    </div>
  </div>
</template>