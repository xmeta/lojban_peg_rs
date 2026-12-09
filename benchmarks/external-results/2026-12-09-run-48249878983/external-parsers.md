# External parser benchmark (pilot, Native AST API)

Generated from raw JSON. Working expectations are not a grammar oracle.
Only cases annotated accept and accepted without warnings by every engine
in every replicate enter the common-success timing table. AST schemas,
diagnostics, allocations and grammar features differ; no claim of identical work.

Measured: 2026-12-09T07:22:22.256782+00:00

| Implementation | Revision | Stripped harness bytes |
|---|---|---:|
| peg | bda8f906c50441c35540a1131b7ae4b1116fcf4b | 886064 |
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
| y-1024 | 1024 | unadjudicated | reject:3 | accept:3 | timeout:3 |
| vowels-1024 | 1024 | unadjudicated | limit:3 | reject:3 | timeout:3 |

## Common-success p50 latency

| Case | peg µs | jbotci µs | gencmu µs | jbotci/peg | gencmu/peg |
|---|---:|---:|---:|---:|---:|
| simple | 1.081 | 8302.539 | 12607.198 | 7680.42× | 11662.53× |
| relative | 1.493 | 9420.113 | 19535.921 | 6309.52× | 13085.01× |
| abstract | 1.572 | 11131.478 | 19490.227 | 7081.09× | 12398.36× |
| elision | 0.982 | 8818.854 | 12782.487 | 8980.50× | 13016.79× |
| connective | 0.942 | 8224.051 | 13001.852 | 8730.42× | 13802.39× |
| zo | 2.964 | 7716.794 | 10613.119 | 2603.51× | 3580.67× |
| zoi | 1.442 | 7899.064 | 14510.142 | 5477.85× | 10062.51× |
| lu | 1.132 | 11513.907 | 12299.342 | 10171.30× | 10865.14× |
| si | 2.564 | 7143.994 | 10524.556 | 2786.27× | 4104.74× |
| text-8 | 8.143 | 37335.151 | 90635.742 | 4585.22× | 11131.19× |

## Per-engine common-success detail

Derived calls/s and MiB/s use inverse median latency, not batch throughput.
RSS is whole-process peak including initialization; N/A means unavailable.

| Case | Engine | n | p50 µs | p95 µs | p99 µs | IQR µs | Calls/s | MiB/s | Peak RSS KiB | Init p50 µs |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| simple | peg | 120 | 1.081 | 1.122 | 1.292 | 0.060 | 925069.4 | 14.998 | 2900 | 74.401 |
| simple | jbotci | 120 | 8302.539 | 8787.908 | 9338.845 | 352.108 | 120.4 | 0.002 | 24128 | 7.140 |
| simple | gencmu | 120 | 12607.198 | 13440.916 | 14126.156 | 712.811 | 79.3 | 0.001 | 54740 | 125495.324 |
| relative | peg | 120 | 1.493 | 1.543 | 1.703 | 0.030 | 669792.4 | 17.247 | 2896 | 75.924 |
| relative | jbotci | 120 | 9420.113 | 11566.652 | 12738.071 | 1165.641 | 106.2 | 0.003 | 24752 | 9.905 |
| relative | gencmu | 120 | 19535.921 | 20241.360 | 20604.644 | 485.649 | 51.2 | 0.001 | 55056 | 122269.519 |
| abstract | peg | 120 | 1.572 | 1.863 | 3.105 | 0.151 | 636132.3 | 16.380 | 2896 | 76.836 |
| abstract | jbotci | 120 | 11131.478 | 12339.241 | 13036.529 | 849.457 | 89.8 | 0.002 | 25240 | 10.416 |
| abstract | gencmu | 120 | 19490.227 | 28416.478 | 29259.764 | 938.489 | 51.3 | 0.001 | 55052 | 124108.542 |
| elision | peg | 120 | 0.982 | 1.042 | 1.212 | 0.029 | 1018329.9 | 16.510 | 2920 | 73.240 |
| elision | jbotci | 120 | 8818.854 | 11733.833 | 12216.858 | 1087.844 | 113.4 | 0.002 | 23952 | 10.055 |
| elision | gencmu | 120 | 12782.487 | 13534.465 | 14559.807 | 606.319 | 78.2 | 0.001 | 55080 | 122856.863 |
| connective | peg | 120 | 0.942 | 1.021 | 1.142 | 0.040 | 1061571.1 | 20.248 | 2936 | 72.910 |
| connective | jbotci | 120 | 8224.051 | 11278.739 | 13380.225 | 1297.339 | 121.6 | 0.002 | 23600 | 12.319 |
| connective | gencmu | 120 | 13001.852 | 17780.674 | 18214.896 | 483.045 | 76.9 | 0.001 | 55084 | 122295.390 |
| zo | peg | 120 | 2.964 | 3.045 | 3.134 | 0.059 | 337381.9 | 5.470 | 2908 | 76.015 |
| zo | jbotci | 120 | 7716.794 | 9785.176 | 11747.283 | 878.249 | 129.6 | 0.002 | 23576 | 9.534 |
| zo | gencmu | 120 | 10613.119 | 11197.898 | 12252.963 | 149.644 | 94.2 | 0.002 | 54960 | 121811.482 |
| zoi | peg | 120 | 1.442 | 1.492 | 1.603 | 0.030 | 693481.3 | 22.486 | 2884 | 75.714 |
| zoi | jbotci | 120 | 7899.064 | 9924.916 | 10363.053 | 1252.199 | 126.6 | 0.004 | 23632 | 9.664 |
| zoi | gencmu | 120 | 14510.142 | 15001.770 | 15294.941 | 180.220 | 68.9 | 0.002 | 54728 | 121647.827 |
| lu | peg | 120 | 1.132 | 1.182 | 1.392 | 0.040 | 883392.2 | 13.479 | 2900 | 74.412 |
| lu | jbotci | 120 | 11513.907 | 13475.017 | 15559.758 | 2365.923 | 86.9 | 0.001 | 24896 | 9.494 |
| lu | gencmu | 120 | 12299.342 | 12909.128 | 13558.422 | 434.231 | 81.3 | 0.001 | 54612 | 122380.676 |
| si | peg | 120 | 2.564 | 2.824 | 3.185 | 0.050 | 390015.6 | 6.323 | 2936 | 75.974 |
| si | jbotci | 120 | 7143.994 | 7753.414 | 8162.028 | 230.476 | 140.0 | 0.002 | 23312 | 11.367 |
| si | gencmu | 120 | 10524.556 | 10935.534 | 11286.741 | 140.721 | 95.0 | 0.002 | 54612 | 121417.881 |
| text-8 | peg | 120 | 8.143 | 8.313 | 8.392 | 0.701 | 122812.4 | 19.208 | 2900 | 76.616 |
| text-8 | jbotci | 120 | 37335.151 | 38969.165 | 39523.768 | 1636.167 | 26.8 | 0.004 | 37660 | 13.490 |
| text-8 | gencmu | 120 | 90635.742 | 95538.296 | 97574.243 | 5368.897 | 11.0 | 0.002 | 61628 | 123754.790 |

Raw JSON contains every individual timing, warm initialization,
per-process peak RSS, verdict and environment. Timeout includes startup,
warmups and all samples. CLI startup is not the warm API timing.
The pilot corpus is not a representative accuracy or completeness claim.
