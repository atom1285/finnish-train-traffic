import Papa from "papaparse";

export const DELAY_BUCKETS = [
  {value: "OnTime", label: "On time / under 5 min"},
  {value: "FiveToTen", label: "5–10 min"},
  {value: "TenToFifteen", label: "10–15 min"},
  {value: "FifteenToThirty", label: "15–30 min"},
  {value: "ThirtyToSixty", label: "30–60 min"},
  {value: "SixtyPlus", label: "> 60 min"},
];

function getPeriodKey(row, period) {
  const year = String(row.year);
  const month = `${year}-${String(row.month).padStart(2, "0")}`;
  if (period === "year") return year;
  if (period === "month") return month;
  return `${month}-${String(row.day).padStart(2, "0")}`;
}

export function parseDelayedTrainsCsv(text) {
  return Papa.parse(text, {header: true, skipEmptyLines: true}).data.map((row) => ({
    year: Number(row.year),
    month: Number(row.month),
    day: Number(row.day || 0),
    key: row.key,
    delayCategory: row.delay_category,
    value: Number(row.value),
    total: Number(row.all),
  }));
}

export function getDelayPeriodOptions(rows, period) {
  return [...new Set(rows.map((row) => getPeriodKey(row, period)))].sort();
}

export function getDelayBreakdownOptions(rows) {
  return [...new Set(rows.map((row) => row.key))].sort();
}

export function toDelayChartData(dailyRows, period, selectedPeriod) {
  const rows = dailyRows.filter((row) => getPeriodKey(row, period) === selectedPeriod);
  const dailyTotals = new Map();
  const bucketTotals = new Map();

  for (const row of rows) {
    const dailyKey = `${getPeriodKey(row, "day")}\u0000${row.key}`;
    dailyTotals.set(dailyKey, row.total);

    const bucketKey = `${row.key}\u0000${row.delayCategory}`;
    bucketTotals.set(bucketKey, (bucketTotals.get(bucketKey) ?? 0) + row.value);
  }

  const totalsByCategory = new Map();
  for (const [dailyKey, total] of dailyTotals) {
    const separator = dailyKey.indexOf("\u0000");
    const category = dailyKey.slice(separator + 1);
    totalsByCategory.set(category, (totalsByCategory.get(category) ?? 0) + total);
  }

  const categories = [...totalsByCategory.keys()].sort();
  const allTotal = [...totalsByCategory.values()].reduce((sum, total) => sum + total, 0);
  const datasets = [
    {key: null, label: "All"},
    ...categories.map((category) => ({key: category, label: category})),
  ].map(({key, label}) => {
    const total = key === null ? allTotal : totalsByCategory.get(key);
    return {
      label,
      data: DELAY_BUCKETS.map((bucket) => {
        const count = key === null
          ? categories.reduce((sum, category) => sum + (bucketTotals.get(`${category}\u0000${bucket.value}`) ?? 0), 0)
          : bucketTotals.get(`${key}\u0000${bucket.value}`) ?? 0;
        return total ? count / total * 100 : 0;
      }),
      borderWidth: 0,
      borderRadius: 2,
      maxBarThickness: 36,
    };
  });

  return {labels: DELAY_BUCKETS.map((bucket) => bucket.label), datasets};
}

export function toDelayOverTimeChartData(dailyRows, period, selectedKey) {
  const labels = getDelayPeriodOptions(dailyRows, period);
  const categories = getDelayBreakdownOptions(dailyRows);
  const dailyTotals = new Map();
  const totals = new Map();
  const bucketTotals = new Map();

  for (const row of dailyRows) {
    const date = getPeriodKey(row, period);
    const categoryKey = `${date}\u0000${row.key}`;
    const dailyKey = `${getPeriodKey(row, "day")}\u0000${row.key}`;
    dailyTotals.set(dailyKey, {categoryKey, total: row.total});

    const bucketKey = `${categoryKey}\u0000${row.delayCategory}`;
    bucketTotals.set(bucketKey, (bucketTotals.get(bucketKey) ?? 0) + row.value);
  }

  for (const {categoryKey, total} of dailyTotals.values()) {
    totals.set(categoryKey, (totals.get(categoryKey) ?? 0) + total);
  }

  const selectedCategories = selectedKey === null ? categories : [selectedKey];
  const datasets = DELAY_BUCKETS.map((bucket) => ({
    label: bucket.label,
    data: labels.map((date) => {
      const observedCategories = selectedCategories.filter((category) => totals.has(`${date}\u0000${category}`));
      if (!observedCategories.length) return null;

      const total = observedCategories.reduce((sum, category) => sum + totals.get(`${date}\u0000${category}`), 0);
      const count = observedCategories.reduce((sum, category) => (
        sum + (bucketTotals.get(`${date}\u0000${category}\u0000${bucket.value}`) ?? 0)
      ), 0);
      return total ? count / total * 100 : 0;
    }),
  }));

  return {labels, datasets};
}