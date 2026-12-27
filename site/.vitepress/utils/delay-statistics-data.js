import Papa from "papaparse";

function getPeriodKey(row, period) {
  const year = String(row.year);
  const month = `${year}-${String(row.month).padStart(2, "0")}`;
  if (period === "year") return year;
  if (period === "month") return month;
  return `${month}-${String(row.day).padStart(2, "0")}`;
}

function getNumber(value) {
  return value === "" ? null : Number(value);
}

export function parseDelayStatisticsCsv(text) {
  return Papa.parse(text, {header: true, skipEmptyLines: true}).data.map((row) => ({
    year: Number(row.year),
    month: Number(row.month),
    day: Number(row.day || 0),
    key: row.key,
    total: Number(row.total_delay),
    average: getNumber(row.average_delay),
    median: getNumber(row.median_delay),
    averageNonNegative: getNumber(row.average_non_negative_delay),
    medianNonNegative: getNumber(row.median_non_negative_delay),
    averageNonOnTime: getNumber(row.average_non_on_time_delay),
    medianNonOnTime: getNumber(row.median_non_on_time_delay),
  }));
}

export function toDelayStatisticsChartData(rows, period, mode, variant) {
  const values = new Map();
  for (const row of rows) {
    values.set(`${getPeriodKey(row, period)}\u0000${row.key}`, row);
  }

  const labels = [...new Set([...values.keys()].map((key) => key.split("\u0000")[0]))].sort();
  const categories = [...new Set([...values.values()].map((row) => row.key))].sort();

  if (mode === "total") {
    return {
      labels,
      datasets: categories.map((category) => ({
        label: `${category} total`,
        category,
        statistic: "total",
        data: labels.map((label) => values.get(`${label}\u0000${category}`)?.total ?? null),
      })),
    };
  }

  const statisticKeys = {
    default: ["average", "median"],
    non_negative: ["averageNonNegative", "medianNonNegative"],
    non_on_time: ["averageNonOnTime", "medianNonOnTime"],
  }[variant];

  return {
    labels,
    datasets: categories.flatMap((category) => statisticKeys.map((statistic) => ({
      label: `${category} ${statistic.startsWith("average") ? "average" : "median"}`,
      category,
      statistic,
      data: labels.map((label) => values.get(`${label}\u0000${category}`)?.[statistic] ?? null),
    }))),
  };
}