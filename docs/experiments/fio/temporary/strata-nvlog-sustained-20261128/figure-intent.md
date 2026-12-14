# Figure intent

- **Claim:** Linux writeback sustains substantially higher foreground bandwidth than Strata and NVLog in the 16 GiB migration experiment.
- **Figure type:** Single-panel vertical bar chart.
- **Scope:** Foreground bandwidth only; sync and migration details remain in the report text.
- **Labels:** Strata, NVLog, Linux writeback.
- **Output width:** Single-column paper figure.

## Thread sweep

- **Claim:** NVLog scales with writer count, Strata saturates after four writers, and both remain below Linux writeback and the raw NVMe limit.
- **Figure type:** Four-series line chart.
- **Scope:** Fixed 16 GiB total write volume at 128 KiB for 1/2/4/8/16/32 threads.
- **Labels:** Strata, NVLog, Linux writeback, NVMe raw device.
- **Output width:** Double-column paper figure.

## One-thread comparison

- **Claim:** At one writer, Strata and NVLog remain below Linux writeback and the raw NVMe device.
- **Figure type:** Single-panel vertical bar chart.
- **Scope:** The `jobs=1` points from `thread-sweep.csv`, using foreground bandwidth only.
- **Labels:** Strata, NVLog, Linux writeback, NVMe raw device.
- **Output width:** Single-column paper figure.

## SATA one-thread comparison

- **Claim:** Compare the sustained foreground bandwidth of the three software stacks with the single-thread SATA raw-device reference.
- **Figure type:** Single-panel vertical bar chart.
- **Scope:** A separate 16 GiB, 128 KiB, one-thread run on `/dev/sda4`.
- **Labels:** Strata, NVLog, Linux writeback, SATA raw device.
- **Output width:** Single-column paper figure.
