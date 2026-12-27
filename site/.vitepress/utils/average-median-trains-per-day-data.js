import Papa from "papaparse";

export function parseTrainCsv(text) {
  const result = Papa.parse(text, { header: true, delimiter: ",", skipEmptyLines: true });
  const [dateKey, categoryKey, averageKey, medianKey] = result.meta.fields;

  return result.data.map((row) => ({
    date: row[dateKey],
    category: row[categoryKey],
    average: Number(row[averageKey]),
    median: Number(row[medianKey]),
  }));
}

export function parseDailyTrainCsv(text) {
  const result = Papa.parse(text, { header: true, delimiter: ",", skipEmptyLines: true });
  const [dateKey, categoryKey, valueKey] = result.meta.fields;

  return result.data.map((row) => ({
    date: row[dateKey],
    category: row[categoryKey],
    value: Number(row[valueKey]),
  }));
}

function getMedian(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
}

export function toChartData(points, period = "month", dailyPoints = []) {
  const values = new Map();
  if (period === "year") {
    const dailyValues = new Map();
    for (const point of dailyPoints) {
      const label = point.date.slice(0, 4);
      const key = `${label}\u0000${point.category}`;
      const categoryValues = dailyValues.get(key) ?? [];
      categoryValues.push(point.value);
      dailyValues.set(key, categoryValues);
    }

    for (const [key, categoryValues] of dailyValues) {
      const average = categoryValues.reduce((sum, value) => sum + value, 0) / categoryValues.length;
      values.set(key, { average, median: getMedian(categoryValues) });
    }
  } else {
    for (const point of points) {
      values.set(`${point.date}\u0000${point.category}`, {
        average: point.average,
        median: point.median,
      });
    }
  }

  const labels = [...new Set([...values.keys()].map((key) => key.split("\u0000")[0]))].sort();
  const categories = [...new Set([...values.keys()].map((key) => key.split("\u0000")[1]))].sort();

  return {
    labels,
    datasets: categories.flatMap((category) => ["average", "median"].map((statistic) => ({
      label: `${category} ${statistic}`,
      data: labels.flatMap((label, x) => {
        const value = values.get(`${label}\u0000${category}`)?.[statistic];
        return value === undefined ? [] : [{ x, y: value }];
      }),
      borderWidth: 2,
      borderDash: statistic === "median" ? [6, 4] : [],
      pointStyle: statistic === "median" ? "rectRot" : "circle",
      pointRadius: 2,
      pointHoverRadius: 6,
      tension: 0.3,
      spanGaps: true,
    }))),
  };
}