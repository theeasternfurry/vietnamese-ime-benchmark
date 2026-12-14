import csv
import json
from pathlib import Path

ROOT = Path("target/criterion")
BASELINES = [
    "baseline-rust",
    "baseline-ffi",
    "baseline-parallel",
    "baseline-ffi-parallel",
]

results = {}

for baseline in BASELINES:
    for estimate_file in ROOT.rglob(f"{baseline}/estimates.json"):
        benchmark = str(estimate_file.parent.parent.relative_to(ROOT))

        with estimate_file.open() as file:
            data = json.load(file)

        mean_ns = data["mean"]["point_estimate"]
        mean_us = mean_ns / 1000

        results.setdefault(benchmark, {})[baseline] = mean_us

# Xuất CSV
output = Path("baseline-summary.csv")

with output.open("w", newline="") as file:
    writer = csv.writer(file)

    writer.writerow(["Benchmark", *BASELINES])

    for benchmark, values in sorted(results.items()):
        writer.writerow([
            benchmark,
            *[
                round(values[baseline], 3)
                if baseline in values else ""
                for baseline in BASELINES
            ],
        ])

# In bảng terminal
headers = ["Benchmark", *BASELINES]
rows = []

for benchmark, values in sorted(results.items()):
    rows.append([
        benchmark,
        *[
            f"{values[baseline]:.3f} us"
            if baseline in values else "-"
            for baseline in BASELINES
        ],
    ])

widths = [
    max(len(str(row[i])) for row in [headers, *rows])
    for i in range(len(headers))
]

def print_row(row):
    print(" | ".join(
        str(value).ljust(widths[i])
        for i, value in enumerate(row)
    ))

print_row(headers)
print("-+-".join("-" * width for width in widths))

for row in rows:
    print_row(row)

print(f"\nExported: {output}")
