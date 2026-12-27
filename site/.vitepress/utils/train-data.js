import Papa from "papaparse";

export function parseTrainCsv(text) {
  const result = Papa.parse(text, { header: true, delimiter: ",", skipEmptyLines: true });
  const [monthKey, categoryKey, valueKey] = result.meta.fields;

  return result.data.map((row) => ({
    date: row[monthKey],
    category: row[categoryKey],
    value: Number(row[valueKey]),
  }));
}

export function toChartData(points, period = "month") {
  const values = new Map();
  for (const point of points) {
    const label = period === "year" ? point.date.slice(0, 4) : period === "month" ? point.date.slice(0, 7) : point.date;
    const key = `${label}\u0000${point.category}`;
    values.set(key, (values.get(key) ?? 0) + point.value);
  }

  const labels = [...new Set([...values.keys()].map((key) => key.split("\u0000")[0]))].sort();
  const categories = [...new Set(points.map((point) => point.category))].sort();

  return {
    labels,
    datasets: categories.map((category) => ({
      label: category,
      data: labels.flatMap((label, x) => {
        const value = values.get(`${label}\u0000${category}`);
        return value === undefined ? [] : [{ x, y: value }];
      }),
      borderColor: category === "Passenger" ? "#4169e1" : category === "Cargo" ? "#f08c46" : "#7b61a8",
      backgroundColor: category === "Passenger" ? "#4169e1" : category === "Cargo" ? "#f08c46" : "#7b61a8",
      borderWidth: 3,
      pointRadius: 4,
      pointHoverRadius: 6,
      tension: 0.3,
      spanGaps: true,
    })),
  };
}