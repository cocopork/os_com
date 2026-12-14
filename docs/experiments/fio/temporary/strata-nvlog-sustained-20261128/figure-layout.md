# Figure layout

- Three evenly spaced bars ordered as Strata, NVLog, and Linux writeback.
- Linear y-axis from zero with the label `Bandwidth (MiB/s)`.
- Exact throughput printed above each bar.
- No legend or in-figure title; category labels identify every bar.
- Horizontal grid lines support value comparison without adding visual weight.

## Thread sweep

- One linear axis shared by all four systems.
- Writer count on the x-axis and aggregate bandwidth on the y-axis.
- Four marker and color combinations, with a single-row legend above the axes.
- No in-figure title; the report caption carries the workload description.

## One-thread comparison

- Four evenly spaced bars in the same system order and colors as the thread-sweep figure.
- Linear y-axis from zero with the label `Bandwidth (MiB/s)`.
- Exact throughput printed above each bar.
- Wrapped category labels avoid a legend and keep the figure readable at single-column width.
- No in-figure title; the report caption carries the workload description.

## SATA one-thread comparison

- Reuse the NVMe one-thread figure's bar order, colors, typography, and exact-value labels.
- Use a zero-based linear y-axis sized to the lower SATA bandwidth range.
- Replace the final category with `SATA raw device`; keep the figure title in the report caption.
