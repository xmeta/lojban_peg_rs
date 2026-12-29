# External parser benchmark (pilot, Native AST API)

Generated from raw JSON. Working expectations are not a grammar oracle.
Only cases annotated accept and accepted without warnings by every engine
in every replicate enter the common-success timing table. AST schemas,
diagnostics, allocations and grammar features differ; no claim of identical work.

Measured: 2026-12-29T11:13:37.344073+00:00

| Implementation | Revision | Stripped harness bytes |
|---|---|---:|
| peg | 998dcff097f1eb76e024decaf6354f44dfd4d661 | 1005272 |
| jbotci | efbca8e3f5aa57f8fa1732f00e9b0f837f9104ce | 24821880 |
| gencmu | 0a09450db0c80802a76354b8f6457813d7e0105a | 10297936 |

## Verdicts (all inputs, every replicate)

| Case | Bytes | Working expectation | peg | jbotci | gencmu |
|---|---:|---|---|---|---|
| simple | 17 | accept | accept:3 | accept:3 | accept:3 |
| relative | 27 | accept | accept:3 | accept:3 | accept:3 |
| abstract | 27 | accept | accept:3 | accept:3 | accept:3 |
| elision | 17 | accept | accept:3 | accept:3 | accept:3 |
| connective | 20 | accept | accept:3 | accept:3 | accept:3 |
| zo | 17 | accept | accept:3 | accept:3 | accept:3 |
| zoi | 34 | accept | accept:3 | accept:3 | accept:3 |
| lu | 16 | accept | accept:3 | accept:3 | accept:3 |
| si | 17 | accept | accept:3 | accept:3 | accept:3 |
| su | 20 | unadjudicated | accept:3 | accept:3 | accept:3 |
| sa | 29 | unadjudicated | accept:3 | accept:3 | accept:3 |
| bad-cluster | 9 | reject | reject:3 | reject:3 | reject:3 |
| bad-cu | 14 | reject | reject:3 | accept-warnings:3 | reject:3 |
| unclosed-zoi | 19 | reject | reject:3 | reject:3 | reject:3 |
| symbols | 12 | unadjudicated | reject:3 | reject:3 | accept:3 |
| nul | 9 | unadjudicated | reject:3 | reject:3 | accept:3 |
| nested | 236 | unadjudicated | limit:3 | accept:3 | accept:3 |
| text-8 | 164 | accept | accept:3 | accept:3 | accept:3 |
| text-32 | 668 | accept | accept:3 | accept:3 | timeout:3 |
| text-128 | 2684 | accept | accept:3 | timeout:3 | timeout:3 |
| y-1024 | 1024 | unadjudicated | accept:3 | accept:3 | timeout:3 |
| vowels-1024 | 1024 | unadjudicated | limit:3 | reject:3 | process-error:2 / timeout:1 |

## Common-success p50 latency

| Case | peg µs | jbotci µs | gencmu µs | jbotci/peg | gencmu/peg |
|---|---:|---:|---:|---:|---:|
| simple | 1.833 | 8118.696 | 12227.980 | 4429.18× | 6671.02× |
| relative | 2.624 | 9274.878 | 19228.972 | 3534.63× | 7328.11× |
| abstract | 2.684 | 10385.617 | 18908.773 | 3869.45× | 7045.00× |
| elision | 1.843 | 8154.251 | 12454.745 | 4424.44× | 6757.86× |
| connective | 1.623 | 7696.041 | 12910.025 | 4741.86× | 7954.42× |
| zo | 3.706 | 7418.175 | 10556.332 | 2001.67× | 2848.44× |
| zoi | 2.294 | 7571.933 | 14411.362 | 3300.76× | 6282.20× |
| lu | 2.073 | 9393.231 | 12161.050 | 4531.23× | 5866.40× |
| si | 3.245 | 7076.622 | 10538.161 | 2180.78× | 3247.51× |
| text-8 | 13.100 | 34971.230 | 86229.780 | 2669.56× | 6582.43× |

## Per-engine common-success detail

Derived calls/s and MiB/s use inverse median latency, not batch throughput.
RSS is whole-process peak including initialization; N/A means unavailable.

| Case | Engine | n | p50 µs | p95 µs | p99 µs | IQR µs | Calls/s | MiB/s | Peak RSS KiB | Init p50 µs |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| simple | peg | 120 | 1.833 | 1.923 | 2.233 | 0.040 | 545553.7 | 8.845 | 3044 | 81.321 |
| simple | jbotci | 120 | 8118.696 | 8240.296 | 8647.215 | 74.352 | 123.2 | 0.002 | 24184 | 7.642 |
| simple | gencmu | 120 | 12227.980 | 12327.095 | 12430.071 | 59.984 | 81.8 | 0.001 | 54560 | 119879.727 |
| relative | peg | 120 | 2.624 | 2.814 | 3.555 | 0.050 | 381097.6 | 9.813 | 2996 | 113.649 |
| relative | jbotci | 120 | 9274.878 | 9663.262 | 9901.019 | 285.991 | 107.8 | 0.003 | 24912 | 9.595 |
| relative | gencmu | 120 | 19228.972 | 21639.846 | 26818.909 | 243.102 | 52.0 | 0.001 | 54628 | 121050.025 |
| abstract | peg | 120 | 2.684 | 3.796 | 7.271 | 0.080 | 372578.2 | 9.594 | 3020 | 80.812 |
| abstract | jbotci | 120 | 10385.617 | 10617.035 | 10703.174 | 115.064 | 96.3 | 0.002 | 25256 | 9.444 |
| abstract | gencmu | 120 | 18908.773 | 20563.312 | 21634.378 | 725.239 | 52.9 | 0.001 | 55148 | 121373.005 |
| elision | peg | 120 | 1.843 | 1.913 | 2.143 | 0.030 | 542593.6 | 8.797 | 3036 | 77.136 |
| elision | jbotci | 120 | 8154.251 | 8844.027 | 9053.563 | 425.663 | 122.6 | 0.002 | 24072 | 8.923 |
| elision | gencmu | 120 | 12454.745 | 12544.056 | 12663.779 | 66.485 | 80.3 | 0.001 | 54668 | 120498.261 |
| connective | peg | 120 | 1.623 | 1.763 | 1.923 | 0.031 | 616142.9 | 11.752 | 3056 | 80.802 |
| connective | jbotci | 120 | 7696.041 | 8121.926 | 8325.142 | 277.488 | 129.9 | 0.002 | 23692 | 10.456 |
| connective | gencmu | 120 | 12910.025 | 13069.960 | 13140.527 | 80.281 | 77.5 | 0.001 | 54992 | 120994.972 |
| zo | peg | 120 | 3.706 | 3.926 | 4.377 | 0.049 | 269832.7 | 4.375 | 3056 | 81.423 |
| zo | jbotci | 120 | 7418.175 | 7670.725 | 7818.537 | 145.049 | 134.8 | 0.002 | 23632 | 11.638 |
| zo | gencmu | 120 | 10556.332 | 10664.952 | 10800.183 | 69.845 | 94.7 | 0.002 | 54664 | 119737.699 |
| zoi | peg | 120 | 2.294 | 2.424 | 2.744 | 0.041 | 435919.8 | 14.135 | 3036 | 80.431 |
| zoi | jbotci | 120 | 7571.933 | 7652.394 | 7711.323 | 58.067 | 132.1 | 0.004 | 23760 | 9.174 |
| zoi | gencmu | 120 | 14411.362 | 14566.525 | 15155.884 | 102.016 | 69.4 | 0.002 | 54628 | 120003.215 |
| lu | peg | 120 | 2.073 | 2.174 | 2.393 | 0.041 | 482392.7 | 7.361 | 3004 | 77.787 |
| lu | jbotci | 120 | 9393.231 | 10407.880 | 13259.161 | 462.236 | 106.5 | 0.002 | 25084 | 8.663 |
| lu | gencmu | 120 | 12161.050 | 12347.802 | 12901.655 | 111.131 | 82.2 | 0.001 | 55040 | 119394.784 |
| si | peg | 120 | 3.245 | 3.315 | 3.495 | 0.031 | 308166.4 | 4.996 | 3024 | 77.387 |
| si | jbotci | 120 | 7076.622 | 7252.167 | 7367.508 | 135.370 | 141.3 | 0.002 | 23552 | 8.904 |
| si | gencmu | 120 | 10538.161 | 10671.435 | 10816.935 | 71.593 | 94.9 | 0.002 | 54684 | 121739.394 |
| text-8 | peg | 120 | 13.100 | 13.670 | 36.776 | 0.130 | 76335.9 | 11.939 | 3012 | 80.140 |
| text-8 | jbotci | 120 | 34971.230 | 37218.531 | 37686.467 | 1047.233 | 28.6 | 0.004 | 38068 | 10.405 |
| text-8 | gencmu | 120 | 86229.780 | 89396.244 | 90281.290 | 1759.909 | 11.6 | 0.002 | 61492 | 121830.496 |

Raw JSON contains every individual timing, warm initialization,
per-process peak RSS, verdict and environment. Timeout includes startup,
warmups and all samples. CLI startup is not the warm API timing.
The pilot corpus is not a representative accuracy or completeness claim.
