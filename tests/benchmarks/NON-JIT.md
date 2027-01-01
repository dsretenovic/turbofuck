# non-JIT results

turbofuck [`0abcb1a`](https://github.com/dsretenovic/turbofuck/commit/0abcb1ae76022be7e286fd7a68a8002aa3973179) · Apple M5 Pro · macOS 27.3.1 · arm64

[Standard](#standard) · [Heavy](#heavy) · [Short](#short) · [Repeat](#repeat-of-close-or-slower-programs) · [Program catalog](PROGRAMS.md) · [Goals](README.md#goals) · [Builds and method](README.md#method)

Each row compares unrounded medians for one program. Lower is faster. A rival must pass every output check for its time to count. When none do, the program has no winner. On short programs a difference within 2% of the rival’s time is close. Exact ties are separate.

Expand the tables for every rival’s time or [failure status](README.md#output-checks). **Bold** marks the lowest median across all tables for that program.

## Standard

2027-01-01 · one warm-up and 5 timed runs · [Raw nanoseconds](results.csv)

turbofuck had the lowest median on **15 of 15** programs. On 15, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 164 of 180 program and configuration pairs.

<details>
<summary>Chart of standard programs (ms)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-dark.svg">
  <img alt="non-JIT medians for 0abcb1a and the fastest matching rival on each standard program, in ms." src="chart-light.svg">
</picture>

</details>

| Program | turbofuck (ms) | Fastest rival | Rival (ms) | Result |
| --- | ---: | --- | ---: | --- |
| Collatz | 411.893 | bf-cpp | 725.161 | Ahead |
| Counter | 2.605 | bf2run | 933.741 | Ahead |
| EasyOpt | 1.312 | tritium | 10.278 | Ahead |
| Factor | 403.888 | bf-cpp | 863.707 | Ahead |
| Hanoi | 3.416 | brainforked | 6.714 | Ahead |
| Life | 2.663 | tritium | 8.259 | Ahead |
| Long | 9.615 | tritium | 22.743 | Ahead |
| Mandelbrot | 233.438 | bffsree | 291.903 | Ahead |
| Prime8 | 12.981 | tritium | 38.185 | Ahead |
| SelfInt | 291.000 | bffsree | 1,229.601 | Ahead |
| Sudoku | 245.056 | bf-cpp | 357.532 | Ahead |
| awib-0.4 | 7.941 | bf2run | 10.008 | Ahead |
| go2bf binary tree | 449.519 | bffsree | 966.070 | Ahead |
| go2bf Fibonacci | 733.398 | bffsree | 1,770.891 | Ahead |
| go2bf Mandelbrot | 2,017.280 | bffsree | 3,164.988 | Ahead |

<details>
<summary>bffsree through tritium (ms)</summary>

| Program | turbofuck | bffsree | bf-cpp | bf2run | bfi | brainforked | tritium |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Collatz | **411.893** | 831.280 | 725.161 | 816.192 | 1,236.235 | 1,031.350 | 818.408 |
| Counter | **2.605** | 1,640.384 | 1,073.079 | 933.741 | 1,369.858 | 1,893.374 | 1,111.672 |
| EasyOpt | **1.312** | 20.024 | 27.568 | 20.230 | 24.122 | 553.252 | 10.278 |
| Factor | **403.888** | 900.740 | 863.707 | 1,365.269 | 1,349.191 | 1,344.703 | 1,244.650 |
| Hanoi | **3.416** | 6.811 | 46.638 | 7.961 | 50.814 | 6.714 | 12.281 |
| Life | **2.663** | 9.330 | 9.419 | 8.971 | 9.494 | 11.285 | 8.259 |
| Long | **9.615** | 27.524 | 241.989 | 399.750 | 359.036 | 518.549 | 22.743 |
| Mandelbrot | **233.438** | 291.903 | 699.058 | 1,162.729 | 1,336.329 | 669.735 | 983.792 |
| Prime8 | **12.981** | 48.508 | 570.598 | 45.565 | 672.434 | 1,517.768 | 38.185 |
| SelfInt | **291.000** | 1,229.601 | 1,680.852 | 1,685.877 | 1,834.538 | 1,871.923 | 1,469.330 |
| Sudoku | **245.056** | 437.659 | 357.532 | 516.392 | different | crash | 395.846 |
| awib-0.4 | **7.941** | crash | crash | 10.008 | 10.463 | crash | 13.207 |
| go2bf binary tree | **449.519** | 966.070 | 2,025.081 | 2,162.000 | 2,123.173 | 2,265.819 | 2,117.388 |
| go2bf Fibonacci | **733.398** | 1,770.891 | 3,560.197 | 3,673.273 | 3,846.793 | 3,738.063 | 3,589.843 |
| go2bf Mandelbrot | **2,017.280** | 3,164.988 | 3,486.843 | 3,617.477 | 3,957.228 | 4,040.850 | 3,457.235 |

</details>

<details>
<summary>bropt through mdl (ms)</summary>

| Program | turbofuck | bropt | brust | bfrs | rbf | bfit | mdl |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Collatz | **411.893** | 794.074 | 1,425.858 | 1,832.613 | 2,109.690 | 1,855.822 | 2,526.483 |
| Counter | **2.605** | 1,459.832 | 2,114.174 | 2,278.769 | 3,697.281 | 2,146.750 | 4,166.455 |
| EasyOpt | **1.312** | 27.664 | 27.965 | 47.410 | 31.795 | 2,364.880 | 56.271 |
| Factor | **403.888** | 1,051.697 | 1,516.906 | 2,173.109 | 2,264.105 | 3,274.852 | 2,929.048 |
| Hanoi | **3.416** | 8.870 | 81.650 | 155.525 | 80.344 | 3,642.419 | 178.226 |
| Life | **2.663** | 9.659 | 9.497 | 19.908 | 14.826 | 710.744 | 20.497 |
| Long | **9.615** | different | different | 744.067 | 558.236 | 3,206.947 | different |
| Mandelbrot | **233.438** | 930.057 | 1,266.789 | 1,759.670 | 1,873.873 | 2,001.402 | 3,315.319 |
| Prime8 | **12.981** | 58.630 | 1,032.523 | 1,222.463 | 1,023.594 | 2,737.706 | 1,585.896 |
| SelfInt | **291.000** | 1,460.929 | 1,859.395 | 1,713.892 | 2,895.565 | 5,569.613 | 9,009.719 |
| Sudoku | **245.056** | 441.007 | 562.128 | 1,097.326 | 825.381 | 3,368.670 | 1,381.310 |
| awib-0.4 | **7.941** | 16.105 | 17.715 | 21.342 | 18.867 | crash | crash |
| go2bf binary tree | **449.519** | 2,158.186 | 2,261.096 | 2,399.221 | 3,062.079 | timeout | timeout |
| go2bf Fibonacci | **733.398** | 3,837.085 | 3,782.095 | 4,075.511 | 4,866.855 | timeout | timeout |
| go2bf Mandelbrot | **2,017.280** | 4,004.925 | 4,369.045 | 5,142.940 | 5,902.549 | timeout | timeout |

</details>

[↑ Back to non-JIT results](#non-jit-results)

## Heavy

2027-01-01 · one warm-up and 5 timed runs · [Raw nanoseconds](results-heavy.csv)

turbofuck had the lowest median on **36 of 36** programs. On 36, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 328 of 432 program and configuration pairs.

<details>
<summary>Chart of heavy programs (ms)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-heavy-dark.svg">
  <img alt="non-JIT medians for 0abcb1a and the fastest matching rival on each heavy program, in ms." src="chart-heavy-light.svg">
</picture>

</details>

| Program | turbofuck (ms) | Fastest rival | Rival (ms) | Result |
| --- | ---: | --- | ---: | --- |
| 3c1u-factor | 116.716 | bf-cpp | 261.042 | Ahead |
| cristofani-bsort | 47.340 | bf2run | 77.273 | Ahead |
| cristofani-dbf2c | 9.349 | bf2run | 15.722 | Ahead |
| cristofani-dvorak | 8.433 | tritium | 28.565 | Ahead |
| cristofani-e | 103.248 | bropt | 298.070 | Ahead |
| cristofani-factorial | 34.395 | bf-cpp | 94.350 | Ahead |
| cristofani-factorial2 | 13.367 | bffsree | 23.957 | Ahead |
| cristofani-fib | 38.431 | bfi | 84.360 | Ahead |
| cristofani-golden | 61.473 | bropt | 187.154 | Ahead |
| cristofani-isort | 47.557 | bf-cpp | 53.314 | Ahead |
| cristofani-linesort | 5.124 | bf-cpp | 101.513 | Ahead |
| cristofani-qsort | 15.540 | bf-cpp | 33.323 | Ahead |
| cristofani-random | 16.062 | bfrs | 43.172 | Ahead |
| cristofani-rot13 | 2.629 | tritium | 21.575 | Ahead |
| cristofani-squares2 | 91.160 | bffsree | 165.166 | Ahead |
| cristofani-thuemorse | 49.290 | bfit | 59.651 | Ahead |
| cristofani-wc | 9.507 | tritium | 14.450 | Ahead |
| fabian-cgbfi | 57.193 | bffsree | 69.424 | Ahead |
| fabian-e | 100.626 | bropt | 296.406 | Ahead |
| fabian-fib | 38.462 | bfi | 84.850 | Ahead |
| fabian-insertionsort | 8.340 | bf-cpp | 9.193 | Ahead |
| fabian-mandelbrot-huge | 1,240.304 | bffsree | 1,550.484 | Ahead |
| fabian-mandelbrot-opt | 228.992 | bffsree | 319.018 | Ahead |
| fabian-mandelbrot-tiny | 60.729 | bffsree | 82.416 | Ahead |
| fabian-mandelbrot-titannic | 91.531 | bffsree | 328.514 | Ahead |
| pablojorge-random | 20.317 | bfrs | 157.077 | Ahead |
| rdebath-Mandelbrot-extreme | 158.443 | bffsree | 194.755 | Ahead |
| rdebath-Mandelbrot-r64 | 226.027 | bffsree | 288.649 | Ahead |
| rdebath-Mandelbrot-tiny | 60.185 | bffsree | 73.637 | Ahead |
| rdebath-Prime-orig | 20.040 | tritium | 33.214 | Ahead |
| rdebath-Zozotez | 5.674 | tritium | 30.786 | Ahead |
| rdebath-al-count-1 | 63.902 | bf2run | 117.694 | Ahead |
| rdebath-al-count-3 | 500.634 | bf2run | 921.097 | Ahead |
| sange-bfcl | 16.501 | tritium | 357.951 | Ahead |
| sange-bfi446 | 99.454 | bf2run | 362.737 | Ahead |
| sange-htmlconv | 8.925 | tritium | 11.828 | Ahead |

<details>
<summary>bffsree through tritium (ms)</summary>

| Program | turbofuck | bffsree | bf-cpp | bf2run | bfi | brainforked | tritium |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-factor | **116.716** | 273.720 | 261.042 | 424.301 | 420.116 | 404.456 | 381.883 |
| cristofani-bsort | **47.340** | crash | 78.287 | 77.273 | crash | 164.075 | 77.655 |
| cristofani-dbf2c | **9.349** | timeout | 44.666 | 15.722 | timeout | 45.268 | 19.641 |
| cristofani-dvorak | **8.433** | timeout | 80.942 | 34.745 | timeout | 73.034 | 28.565 |
| cristofani-e | **103.248** | timeout | different | timeout | different | timeout | timeout |
| cristofani-factorial | **34.395** | 141.792 | 94.350 | 149.171 | 113.624 | 151.714 | 108.205 |
| cristofani-factorial2 | **13.367** | 23.957 | different | 28.899 | 29.060 | 39.286 | 29.776 |
| cristofani-fib | **38.431** | 97.092 | 95.273 | 102.983 | 84.360 | 159.401 | 108.055 |
| cristofani-golden | **61.473** | timeout | different | timeout | timeout | timeout | timeout |
| cristofani-isort | **47.557** | crash | 53.314 | 62.369 | timeout | 57.243 | 62.274 |
| cristofani-linesort | **5.124** | crash | 101.513 | 104.459 | crash | 108.511 | 109.891 |
| cristofani-qsort | **15.540** | crash | 33.323 | 33.392 | crash | 38.937 | 33.347 |
| cristofani-random | **16.062** | timeout | different | timeout | different | timeout | timeout |
| cristofani-rot13 | **2.629** | timeout | 68.024 | 24.917 | timeout | 65.490 | 21.575 |
| cristofani-squares2 | **91.160** | 165.166 | different | 182.511 | 189.831 | 280.524 | 205.119 |
| cristofani-thuemorse | **49.290** | 70.951 | 120.696 | 90.958 | 97.601 | 120.293 | 121.458 |
| cristofani-wc | **9.507** | timeout | different | 17.754 | timeout | 26.484 | 14.450 |
| fabian-cgbfi | **57.193** | 69.424 | 88.153 | 116.692 | 114.423 | 127.023 | 109.161 |
| fabian-e | **100.626** | timeout | different | timeout | different | timeout | timeout |
| fabian-fib | **38.462** | 96.404 | 92.845 | 100.412 | 84.850 | 157.834 | 107.741 |
| fabian-insertionsort | **8.340** | crash | 9.193 | 10.528 | timeout | 9.673 | 10.760 |
| fabian-mandelbrot-huge | **1,240.304** | 1,550.484 | 3,726.986 | 6,064.039 | 7,075.259 | 3,566.852 | 5,264.809 |
| fabian-mandelbrot-opt | **228.992** | 319.018 | 681.153 | 1,115.495 | 1,306.560 | 658.559 | 969.796 |
| fabian-mandelbrot-tiny | **60.729** | 82.416 | 173.360 | 282.092 | 331.132 | 312.302 | 245.107 |
| fabian-mandelbrot-titannic | **91.531** | 328.514 | 780.422 | 1,261.594 | 1,494.150 | 753.997 | 1,091.021 |
| pablojorge-random | **20.317** | timeout | different | timeout | different | timeout | timeout |
| rdebath-Mandelbrot-extreme | **158.443** | 194.755 | 457.097 | 734.430 | 871.629 | 445.340 | 639.777 |
| rdebath-Mandelbrot-r64 | **226.027** | 288.649 | 684.789 | 1,120.163 | 1,308.039 | 655.013 | 969.145 |
| rdebath-Mandelbrot-tiny | **60.185** | 73.637 | 172.235 | 280.973 | 328.101 | 163.798 | 243.757 |
| rdebath-Prime-orig | **20.040** | 43.201 | 515.540 | 42.403 | 598.801 | 1,364.372 | 33.214 |
| rdebath-Zozotez | **5.674** | 57.024 | 75.213 | 99.017 | timeout | 129.497 | 30.786 |
| rdebath-al-count-1 | **63.902** | 202.383 | 138.733 | 117.694 | 173.058 | 235.367 | 142.061 |
| rdebath-al-count-3 | **500.634** | 1,604.370 | 1,064.163 | 921.097 | 1,369.969 | 1,872.569 | 1,210.366 |
| sange-bfcl | **16.501** | different | different | different | different | different | 357.951 |
| sange-bfi446 | **99.454** | crash | 6,193.626 | 362.737 | crash | 9,404.504 | 7,695.698 |
| sange-htmlconv | **8.925** | error | 43.768 | 13.389 | timeout | 566.000 | 11.828 |

</details>

<details>
<summary>bropt through mdl (ms)</summary>

| Program | turbofuck | bropt | brust | bfrs | rbf | bfit | mdl |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-factor | **116.716** | 325.825 | 435.670 | 640.463 | 671.215 | 867.303 | 869.558 |
| cristofani-bsort | **47.340** | 91.021 | 152.729 | 193.003 | 293.799 | crash | crash |
| cristofani-dbf2c | **9.349** | 43.373 | 47.528 | 49.033 | 60.646 | timeout | crash |
| cristofani-dvorak | **8.433** | 63.744 | 63.928 | 65.326 | 58.069 | timeout | crash |
| cristofani-e | **103.248** | 298.070 | 356.236 | 430.147 | 455.334 | stderr | 745.452 |
| cristofani-factorial | **34.395** | 125.293 | 157.918 | 163.827 | 174.337 | 392.388 | 259.939 |
| cristofani-factorial2 | **13.367** | 25.798 | 38.788 | 40.590 | 55.918 | 86.110 | 64.723 |
| cristofani-fib | **38.431** | 121.207 | 136.954 | 140.523 | 131.859 | 235.005 | 200.135 |
| cristofani-golden | **61.473** | 187.154 | 207.321 | 244.766 | 285.898 | stderr | 412.708 |
| cristofani-isort | **47.557** | 64.731 | 101.008 | 130.747 | 176.365 | crash | crash |
| cristofani-linesort | **5.124** | 104.792 | 117.523 | 127.524 | 159.789 | crash | crash |
| cristofani-qsort | **15.540** | 33.703 | 39.467 | 47.515 | 60.809 | crash | crash |
| cristofani-random | **16.062** | different | different | 43.172 | 54.234 | stderr | different |
| cristofani-rot13 | **2.629** | 44.992 | 49.078 | 69.091 | 72.500 | timeout | crash |
| cristofani-squares2 | **91.160** | 297.362 | 395.683 | 427.179 | 532.921 | 523.974 | 627.315 |
| cristofani-thuemorse | **49.290** | 110.678 | 129.738 | 96.798 | 109.643 | 59.651 | 172.093 |
| cristofani-wc | **9.507** | 18.942 | 28.060 | 30.450 | 45.889 | timeout | crash |
| fabian-cgbfi | **57.193** | 113.000 | 135.593 | 162.164 | 184.827 | 421.737 | 513.163 |
| fabian-e | **100.626** | 296.406 | 357.246 | 429.726 | 454.310 | stderr | 738.939 |
| fabian-fib | **38.462** | 121.072 | 136.887 | 143.813 | 134.351 | 245.958 | 203.203 |
| fabian-insertionsort | **8.340** | 10.824 | 16.767 | 21.187 | 27.789 | crash | crash |
| fabian-mandelbrot-huge | **1,240.304** | 4,990.943 | 6,691.095 | 9,501.188 | timeout | timeout | timeout |
| fabian-mandelbrot-opt | **228.992** | 907.069 | 1,244.695 | 1,704.121 | 1,866.364 | 1,968.331 | 3,237.859 |
| fabian-mandelbrot-tiny | **60.729** | 232.611 | 310.376 | 433.523 | 469.379 | 497.544 | 832.193 |
| fabian-mandelbrot-titannic | **91.531** | 353.568 | 481.064 | 681.423 | 719.991 | 2,218.656 | 1,273.074 |
| pablojorge-random | **20.317** | different | different | 157.077 | 199.170 | stderr | different |
| rdebath-Mandelbrot-extreme | **158.443** | 606.323 | 840.615 | 1,171.567 | 1,240.417 | 1,304.988 | 2,185.257 |
| rdebath-Mandelbrot-r64 | **226.027** | 914.844 | 1,228.966 | 1,733.480 | 1,871.804 | 1,955.048 | 3,325.234 |
| rdebath-Mandelbrot-tiny | **60.185** | 230.771 | 312.105 | 431.485 | 467.605 | 489.402 | 823.542 |
| rdebath-Prime-orig | **20.040** | 47.873 | 915.103 | 1,093.172 | 949.862 | 2,317.725 | 1,421.749 |
| rdebath-Zozotez | **5.674** | 95.306 | 114.481 | 85.515 | 40.094 | 175.713 | 318.191 |
| rdebath-al-count-1 | **63.902** | 177.715 | 263.039 | 283.397 | 466.876 | 267.014 | 524.445 |
| rdebath-al-count-3 | **500.634** | 1,457.193 | 2,079.069 | 2,249.544 | 3,590.427 | 2,110.081 | 4,124.916 |
| sange-bfcl | **16.501** | different | different | 385.564 | 518.587 | different | crash |
| sange-bfi446 | **99.454** | timeout | timeout | 8,310.232 | timeout | crash | crash |
| sange-htmlconv | **8.925** | 15.266 | 21.554 | 32.247 | 23.102 | timeout | crash |

</details>

[↑ Back to non-JIT results](#non-jit-results)

## Short

2027-01-01 · one warm-up and 251 timed runs, 5 for entries marked † in the expanded tables · [Raw nanoseconds](results-short.csv)

turbofuck had the lowest median on **129 of 132** programs. On 21, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 1448 of 1584 program and configuration pairs.

**Programs where a rival had a lower median**

| Program | Rival | How much longer turbofuck took | Result |
| --- | --- | ---: | --- |
| rdebath-cristofd-30000 | bfi | 1.73% | Close |
| lukad-mulrun | tritium | 0.68% | Close |
| rdebath-Bench | bf2run | 0.22% | Close |

<details>
<summary>Chart of short programs (µs)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-short-dark.svg">
  <img alt="non-JIT medians for 0abcb1a and the fastest matching rival on each short program, in µs." src="chart-short-light.svg">
</picture>

</details>

| Program | turbofuck (µs) | Fastest rival | Rival (µs) | Result |
| --- | ---: | --- | ---: | --- |
| 3c1u-bench | 1,055.33 | tritium | 1,075.62 | Close |
| cristofani-392quine | 978.42 | bffsree | 1,035.62 | Ahead |
| cristofani-400quine | 977.08 | bffsree | 1,034.17 | Ahead |
| cristofani-chessboard | 1,067.58 | bf-cpp | 1,157.08 | Ahead |
| cristofani-dquine | 957.04 | bffsree | 993.67 | Ahead |
| cristofani-head | 936.71 | bfi | 961.00 | Ahead |
| cristofani-jabh | 937.42 | bfi | 950.75 | Close |
| cristofani-life | 1,343.25 | bffsree | 1,551.75 | Ahead |
| cristofani-sierpinski | 963.04 | bfi | 979.58 | Close |
| cristofani-squares | 1,067.67 | bfi | 1,074.62 | Close |
| cristofani-tictactoe | 3,239.71 | bffsree | 4,969.08 | Ahead |
| cristofani-xmastree | 964.62 | bf2run | 1,026.33 | Ahead |
| fabian-abc | 949.75 | bfi | 973.71 | Ahead |
| fabian-asciiart | 1,145.58 | bf2run | 1,232.00 | Ahead |
| fabian-awib | 3,568.08 | bf-cpp | 3,807.12 | Ahead |
| fabian-bench-2 | 1,048.04 | tritium | 1,064.46 | Close |
| fabian-busy-beaver | 3,041.79 | bffsree | 18,528.38 | Ahead |
| fabian-cat-3 | 1,434.33 | rbf | 2,917.79 | Ahead |
| fabian-cell-size-4 | 977.42 | bf-cpp | 1,057.38 | Ahead |
| fabian-cell-size-5 | 952.96 | bf-cpp | 994.21 | Ahead |
| fabian-hanoi-opt | 2,874.54 | bf-cpp | 4,372.50 | Ahead |
| fabian-hello | 935.33 | bfi | 943.67 | Close |
| fabian-hello-short | 932.17 | bfi | 942.38 | Close |
| fabian-order | 976.21 | bf-cpp | 1,050.79 | Ahead |
| fabian-packbits | 924.25 | bf-cpp | 951.58 | Ahead |
| fabian-password-vault | 972.38 | bf-cpp | 1,052.17 | Ahead |
| fabian-power | 923.50 | bf-cpp | 948.00 | Ahead |
| fabian-prttab | 943.96 | bffsree | 1,006.42 | Ahead |
| fabian-quine-540 | 970.58 | bffsree | 1,041.46 | Ahead |
| fabian-squares | 1,115.12 | bf-cpp | 1,132.71 | Close |
| frerich-bottles-101 | 1,002.29 | bfit | 1,175.46 | Ahead |
| frerich-hello | 926.96 | bfi | 952.46 | Ahead |
| lukad-loops | 1,025.54 | tritium | 1,043.75 | Close |
| lukad-mulrun | 1,059.00 | tritium | 1,051.88 | Close |
| lukad-scan | 1,056.29 | bffsree | 1,325.29 | Ahead |
| lukad-writes | 3,757.75 | bfit | 4,499.62 | Ahead |
| lukad-writes_nl | 3,745.62 | bfit | 4,480.46 | Ahead |
| pablojorge-bizzfuzz | 961.12 | bffsree | 1,008.67 | Ahead |
| pablojorge-test | 920.83 | bfi | 922.92 | Close |
| rdebath-Beer | 1,123.88 | bf2run | 1,228.83 | Ahead |
| rdebath-Bench | 986.17 | bf2run | 984.04 | Close |
| rdebath-BusyBeaver | 3,030.17 | bffsree | 18,251.71 | Ahead |
| rdebath-Cellsize | 964.42 | bf-cpp | 1,007.25 | Ahead |
| rdebath-Cellsize2 | 964.79 | bf-cpp | 1,021.50 | Ahead |
| rdebath-Cellsize3 | 945.96 | bf-cpp | 986.67 | Ahead |
| rdebath-Cellsize4 | 969.38 | bf-cpp | 1,049.12 | Ahead |
| rdebath-Cellsize5 | 941.96 | bf-cpp | 982.92 | Ahead |
| rdebath-Endtest | 933.88 | rbf | 1,094.62 | Ahead |
| rdebath-Euler1 | 958.00 | bf-cpp | 1,012.12 | Ahead |
| rdebath-Euler1-orig | 939.04 | bf-cpp | 977.12 | Ahead |
| rdebath-Euler5 | 1,004.79 | bf-cpp | 1,042.00 | Ahead |
| rdebath-Euler5-orig | 1,005.62 | bf-cpp | 1,011.62 | Close |
| rdebath-Golden | 3,820.00 | bf-cpp | 7,257.38 | Ahead |
| rdebath-Hello | 939.08 | bfi | 955.00 | Close |
| rdebath-Hello2 | 939.29 | bfi | 952.04 | Close |
| rdebath-Kiloseconds | 946.58 | bf-cpp | 1,000.75 | Ahead |
| rdebath-LostKng | 6,287.79 | bf-cpp | 6,978.58 | Ahead |
| rdebath-OptimTease | 1,855.96 | bf-cpp | 2,581.71 | Ahead |
| rdebath-PIdigits | 1,545.04 | bf-cpp | 4,636.38 | Ahead |
| rdebath-PIdigits-orig | 965.54 | bf-cpp | 1,016.62 | Ahead |
| rdebath-Precalc | 947.46 | bf-cpp | 984.96 | Ahead |
| rdebath-PrecalcBreak | 947.50 | bf-cpp | 987.75 | Ahead |
| rdebath-Prime2 | 997.96 | bf-cpp | 1,109.67 | Ahead |
| rdebath-Prttab | 954.42 | bffsree | 1,004.54 | Ahead |
| rdebath-Skiploop | 1,013.33 | bf-cpp | 1,105.21 | Ahead |
| rdebath-Sorry-needs-16 | 940.88 | bf2run | 967.00 | Ahead |
| rdebath-Sorry-needs-32 | 945.50 | bfi | 966.46 | Ahead |
| rdebath-Tribit | 932.46 | bffsree | 963.92 | Ahead |
| rdebath-al-count-0 | 929.17 | bfi | 933.62 | Close |
| rdebath-bitwidth | 975.33 | bf-cpp | 1,037.38 | Ahead |
| rdebath-cell-max | 960.17 | bffsree | 984.42 | Ahead |
| rdebath-cell-type | 943.79 | bffsree | 970.29 | Ahead |
| rdebath-cells100k | 1,077.50 | bf2run | 1,206.79 | Ahead |
| rdebath-cells30k | 998.25 | bffsree | 1,010.08 | Close |
| rdebath-chess | 976.83 | bf-cpp | 1,073.50 | Ahead |
| rdebath-cristofd-30000 | 1,041.62 | bfi | 1,023.88 | Close |
| rdebath-cristofd-endtest | 932.75 | tritium | 1,022.58 | Ahead |
| rdebath-cristofd-misctest | 940.88 | bfi | 950.75 | Close |
| rdebath-div10 | 928.58 | bfi | 949.54 | Ahead |
| rdebath-fibint | 1,342.21 | bf-cpp | 1,509.96 | Ahead |
| rdebath-hellbox-103 | 942.83 | bfi | 966.71 | Ahead |
| rdebath-hello_ | 937.42 | bfi | 947.67 | Close |
| rdebath-md5.gw | 936.67 | bfi | 964.04 | Ahead |
| rdebath-md5.hw | 924.04 | bfi | 946.38 | Ahead |
| rdebath-mul10 | 921.25 | bfi | 936.62 | Close |
| rdebath-numwarp | 988.04 | bf-cpp | 1,040.38 | Ahead |
| rdebath-oobrain | 1,084.50 | bf-cpp | 1,240.00 | Ahead |
| rdebath-squaresums | 995.42 | bf2run | 1,003.17 | Close |
| rdebath-too-slow | 939.29 | bf-cpp | 981.42 | Ahead |
| rdebath-txtbf | 2,052.71 | bf2run | 4,233.67 | Ahead |
| rdebath-utm | 2,353.12 | bf-cpp | 3,320.88 | Ahead |
| rdebath-varia | 927.08 | bfi | 937.67 | Close |
| sange-196 | 1,029.46 | bf-cpp | 1,059.96 | Ahead |
| sange-196-commented | 1,031.08 | bf-cpp | 1,063.42 | Ahead |
| sange-2d_table | 937.00 | bf-cpp | 974.33 | Ahead |
| sange-666 | 932.04 | bfi | 937.29 | Close |
| sange-99botles | 1,186.33 | bf2run | 1,284.50 | Ahead |
| sange-BFI | 1,520.54 | bf-cpp | 2,029.75 | Ahead |
| sange-HELLOUM | 940.17 | bfi | 947.67 | Close |
| sange-PI16 | 1,384.12 | bffsree | 2,118.96 | Ahead |
| sange-QUINEBF1 | 950.50 | bfi | 994.21 | Ahead |
| sange-QUINEBF2 | 976.71 | bffsree | 1,060.00 | Ahead |
| sange-QUINEBF3 | 983.21 | rbf | 1,166.08 | Ahead |
| sange-beer | 1,111.00 | bffsree | 1,219.12 | Ahead |
| sange-bockbeer | 1,021.08 | bffsree | 1,178.04 | Ahead |
| sange-cat | 1,515.12 | bf2run | 3,004.88 | Ahead |
| sange-cat2 | 1,434.38 | rbf | 2,657.92 | Ahead |
| sange-char | 927.21 | bfi | 941.08 | Close |
| sange-css-brainfuck | 983.50 | bf-cpp | 1,085.88 | Ahead |
| sange-fibo7 | 926.29 | bfi | 950.54 | Ahead |
| sange-gameoflife | 9,056.29 | tritium | 44,604.04 | Ahead |
| sange-hanoi | 3,046.04 | brainforked | 6,191.33 | Ahead |
| sange-hello2 | 928.29 | bfi | 942.08 | Close |
| sange-hello3 | 927.54 | bfi | 938.00 | Close |
| sange-hello_world | 926.75 | bfi | 936.38 | Close |
| sange-hellom | 924.46 | bfi | 934.88 | Close |
| sange-jb-quine | 1,256.17 | bffsree | 1,591.92 | Ahead |
| sange-mul | 924.71 | bfi | 933.00 | Close |
| sange-numwarp | 964.54 | bf-cpp | 1,002.50 | Ahead |
| sange-oobrain | 1,083.54 | bf-cpp | 1,250.29 | Ahead |
| sange-quine-bock | 1,931.79 | bffsree | 3,331.08 | Ahead |
| sange-quine410 | 979.58 | bffsree | 1,035.50 | Ahead |
| sange-quine414 | 978.08 | bffsree | 1,039.62 | Ahead |
| sange-quine505 | 968.62 | bffsree | 1,015.17 | Ahead |
| sange-quinebf | 955.46 | bf2run | 993.88 | Ahead |
| sange-rev | 1,601.79 | bf2run | 3,006.33 | Ahead |
| sange-ryan-beer | 1,012.71 | bffsree | 1,153.88 | Ahead |
| sange-ryanquine | 1,189.50 | rbf | 2,263.54 | Ahead |
| sange-selfportrait | 3,028.96 | bffsree | 5,954.25 | Ahead |
| sange-triangle | 965.29 | bffsree | 1,013.71 | Ahead |
| sange-varia | 929.00 | bfi | 943.12 | Close |
| sange-yapi | 1,096.12 | bf-cpp | 1,350.58 | Ahead |

<details>
<summary>bffsree through tritium (µs)</summary>

| Program | turbofuck | bffsree | bf-cpp | bf2run | bfi | brainforked | tritium |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-bench | **1,055.33** | 14,001.58† | 51,193.54† | 12,812.33† | 66,713.46† | 8,101.92 | 1,075.62 |
| cristofani-392quine | **978.42** | 1,035.62 | 1,085.96 | 1,081.17 | 1,072.38 | 1,102.79 | 1,145.75 |
| cristofani-400quine | **977.08** | 1,034.17 | 1,090.38 | 1,083.17 | 1,078.08 | 1,104.12 | 1,153.46 |
| cristofani-chessboard | **1,067.58** | 1,174.62 | 1,157.08 | 1,163.17 | different | 1,226.08 | 1,321.83 |
| cristofani-dquine | **957.04** | 993.67 | 1,003.79 | 1,001.58 | 1,006.17 | 1,022.96 | 1,095.71 |
| cristofani-head | **936.71** | 1,130.79 | 1,144.33 | 971.38 | 961.00 | 1,153.00 | 1,044.08 |
| cristofani-jabh | **937.42** | 958.29 | 970.25 | 962.04 | 950.75 | 979.00 | 1,027.25 |
| cristofani-life | **1,343.25** | 1,551.75 | 1,689.54 | 1,660.33 | 1,719.08 | 1,853.58 | 1,690.00 |
| cristofani-sierpinski | **963.04** | 991.58 | 1,013.42 | 991.67 | 979.58 | 1,029.04 | 1,068.67 |
| cristofani-squares | **1,067.67** | 1,117.58 | 1,074.79 | 1,097.25 | 1,074.62 | 1,302.54 | 1,139.04 |
| cristofani-tictactoe | **3,239.71** | 4,969.08 | 5,188.62 | 6,465.92 | 6,983.00 | 7,214.75 | 5,224.67 |
| cristofani-xmastree | **964.62** | crash | different | 1,026.33 | crash | 1,076.96 | 1,137.71 |
| fabian-abc | **949.75** | 981.38 | 990.08 | 981.83 | 973.71 | 1,000.75 | 1,062.38 |
| fabian-asciiart | **1,145.58** | timeout | 1,792.42 | 1,232.00 | timeout | 5,222.00 | 1,378.67 |
| fabian-awib | **3,568.08** | crash | 3,807.12 | 4,863.21 | 5,681.25 | 6,786.33 | 8,822.25 |
| fabian-bench-2 | **1,048.04** | 14,008.00† | 49,464.29† | 12,761.00† | 67,169.71† | 8,091.29 | 1,064.46 |
| fabian-busy-beaver | **3,041.79** | 18,528.38† | 45,608.42† | 45,638.54† | 46,555.29† | 45,964.17† | 45,114.54† |
| fabian-cat-3 | **1,434.33** | crash | crash | 3,117.08 | crash | 39,579.75† | 5,695.83 |
| fabian-cell-size-4 | **977.42** | 1,126.83 | 1,057.38 | 1,144.00 | 1,233.46 | 1,136.96 | 1,226.54 |
| fabian-cell-size-5 | **952.96** | 999.92 | 994.21 | 999.62 | 1,014.54 | 1,015.21 | 1,113.12 |
| fabian-hanoi-opt | **2,874.54** | 5,659.21 | 4,372.50 | 6,972.33 | 6,350.33 | 5,964.50 | 8,417.38 |
| fabian-hello | **935.33** | 957.71 | 969.12 | 960.92 | 943.67 | 973.12 | 1,022.71 |
| fabian-hello-short | **932.17** | 956.46 | 966.58 | 960.33 | 942.38 | 972.12 | 1,016.62 |
| fabian-order | **976.21** | timeout | 1,050.79 | 1,267.50 | crash | crash | 1,440.79 |
| fabian-packbits | **924.25** | 952.29 | 951.58 | 958.75 | 955.21 | 967.33 | 1,022.50 |
| fabian-password-vault | **972.38** | different | 1,052.17 | 1,084.83 | different | 1,083.17 | 4,542.12 |
| fabian-power | **923.50** | 949.83 | 948.00 | 956.00 | 948.08 | 966.25 | 994.00 |
| fabian-prttab | **943.96** | 1,006.42 | 1,006.67 | 1,024.00 | 1,041.62 | 1,037.38 | 1,133.38 |
| fabian-quine-540 | **970.58** | 1,041.46 | 1,103.92 | 1,102.04 | 1,103.96 | 1,123.17 | 1,177.42 |
| fabian-squares | **1,115.12** | 1,206.29 | 1,132.71 | 1,170.17 | 1,138.38 | 1,500.92 | 1,198.79 |
| frerich-bottles-101 | **1,002.29** | crash | 1,246.92 | 1,265.42 | 1,285.46 | 1,303.96 | 1,479.79 |
| frerich-hello | **926.96** | different | 962.79 | 957.38 | 952.46 | 968.71 | 1,000.71 |
| lukad-loops | **1,025.54** | 1,063.79 | 7,555.71 | 1,056.96 | 8,019.62 | 9,226.50 | 1,043.75 |
| lukad-mulrun | 1,059.00 | 11,940.42† | 7,477.04 | 11,251.04† | 11,542.79† | 895,408.54† | **1,051.88** |
| lukad-scan | **1,056.29** | 1,325.29 | 1,516.33 | 1,673.75 | 1,744.42 | 1,607.17 | 9,478.50 |
| lukad-writes | **3,757.75** | 11,649.58† | 20,753.92† | 12,147.42† | 12,582.17† | 21,930.04† | 26,362.08† |
| lukad-writes_nl | **3,745.62** | 12,539.71† | 21,334.33† | 12,336.38† | 14,327.21† | 20,619.92† | 26,373.50† |
| pablojorge-bizzfuzz | **961.12** | 1,008.67 | 1,026.54 | 1,035.67 | 1,036.83 | 1,052.54 | 1,100.38 |
| pablojorge-test | **920.83** | 936.62 | 945.33 | 936.58 | 922.92 | 950.50 | 976.29 |
| rdebath-Beer | **1,123.88** | 1,229.54 | 1,329.50 | 1,228.83 | 1,257.38 | 1,455.04 | 1,543.33 |
| rdebath-Bench | 986.17 | 989.46 | 2,109.08 | **984.04** | 4,083.83 | 2,201.96 | 1,020.38 |
| rdebath-BusyBeaver | **3,030.17** | 18,251.71† | 45,618.96† | 45,524.29† | 46,564.71† | 45,815.92† | 45,084.50† |
| rdebath-Cellsize | **964.42** | 1,016.38 | 1,007.25 | 1,024.25 | 1,044.42 | 1,037.67 | 1,132.25 |
| rdebath-Cellsize2 | **964.79** | 1,077.71 | 1,021.50 | 1,082.62 | 1,148.92 | 1,073.46 | 1,152.54 |
| rdebath-Cellsize3 | **945.96** | 988.04 | 986.67 | 991.08 | 1,001.46 | 1,002.29 | 1,044.54 |
| rdebath-Cellsize4 | **969.38** | 1,114.12 | 1,049.12 | 1,127.62 | 1,216.67 | 1,124.54 | 1,215.83 |
| rdebath-Cellsize5 | **941.96** | 987.00 | 982.92 | 991.71 | 1,000.83 | 999.46 | 1,101.12 |
| rdebath-Endtest | **933.88** | different | different | different | different | different | 1,120.79 |
| rdebath-Euler1 | **958.00** | 1,029.17 | 1,012.12 | 1,031.79 | 1,059.83 | 1,107.00 | 1,159.67 |
| rdebath-Euler1-orig | **939.04** | 984.33 | 977.12 | 985.08 | 992.46 | 1,054.71 | 1,073.96 |
| rdebath-Euler5 | **1,004.79** | different | 1,042.00 | 1,132.67 | 1,215.04 | crash | 1,235.29 |
| rdebath-Euler5-orig | **1,005.62** | different | 1,011.62 | 1,103.08 | 1,160.88 | 1,096.58 | 1,183.29 |
| rdebath-Golden | **3,820.00** | 7,464.54 | 7,257.38 | 7,990.75 | different | 12,066.12† | 7,869.71 |
| rdebath-Hello | **939.08** | 966.67 | timeout | 965.58 | 955.00 | 983.38 | 1,028.54 |
| rdebath-Hello2 | **939.29** | 963.54 | 973.67 | 962.33 | 952.04 | 979.08 | 1,029.25 |
| rdebath-Kiloseconds | **946.58** | error | 1,000.75 | 1,018.00 | different | 1,022.42 | 1,794.92 |
| rdebath-LostKng | **6,287.79** | crash | 6,978.58 | 40,477.71† | 60,806.25† | crash | 61,545.00† |
| rdebath-OptimTease | **1,855.96** | crash | 2,581.71 | 6,532.54 | crash | 5,884.83 | 633,613.29† |
| rdebath-PIdigits | **1,545.04** | 8,065.04 | 4,636.38 | 5,572.50 | 5,893.46 | 7,411.62 | 5,332.04 |
| rdebath-PIdigits-orig | **965.54** | 1,034.46 | 1,016.62 | 1,029.33 | 1,030.29 | 1,044.29 | 1,123.92 |
| rdebath-Precalc | **947.46** | 987.83 | 984.96 | 988.75 | 1,002.25 | 1,005.79 | 1,043.42 |
| rdebath-PrecalcBreak | **947.50** | 991.75 | 987.75 | 994.42 | 1,002.92 | 1,004.08 | 1,047.42 |
| rdebath-Prime2 | **997.96** | 1,149.00 | 1,109.67 | 1,170.08 | different | 1,240.67 | 1,344.92 |
| rdebath-Prttab | **954.42** | 1,004.54 | 1,007.21 | 1,011.50 | 1,030.83 | 1,032.21 | 1,119.50 |
| rdebath-Skiploop | **1,013.33** | 1,978.54 | 1,105.21 | 2,479.21 | 2,918.67 | 1,639.71 | 2,140.83 |
| rdebath-Sorry-needs-16 | **940.88** | 971.67 | 981.71 | 967.00 | 968.38 | crash | 1,015.67 |
| rdebath-Sorry-needs-32 | **945.50** | 970.33 | 989.92 | 970.71 | 966.46 | crash | 1,018.88 |
| rdebath-Tribit | **932.46** | 963.92 | 972.46 | 969.33 | 964.12 | 979.50 | 1,033.46 |
| rdebath-al-count-0 | **929.17** | 947.00 | 964.08 | 949.21 | 933.62 | 967.29 | 1,012.42 |
| rdebath-bitwidth | **975.33** | different | 1,037.38 | 1,131.67 | 1,203.96 | 1,106.38 | 1,261.83 |
| rdebath-cell-max | **960.17** | 984.42 | 991.38 | 987.58 | 990.25 | 1,008.38 | 1,085.00 |
| rdebath-cell-type | **943.79** | 970.29 | 982.25 | 971.17 | 973.33 | crash | 1,016.75 |
| rdebath-cells100k | **1,077.50** | 1,294.00 | crash | 1,206.79 | crash | 1,362.88 | 1,227.58 |
| rdebath-cells30k | **998.25** | 1,010.08 | 1,015.54 | 1,023.25 | 1,012.25 | 1,032.54 | 1,078.46 |
| rdebath-chess | **976.83** | 1,077.12 | 1,073.50 | 1,104.00 | 1,155.42 | 1,183.25 | 1,290.67 |
| rdebath-cristofd-30000 | 1,041.62 | 1,045.17 | 1,042.88 | 1,060.71 | **1,023.88** | 1,100.75 | 1,121.21 |
| rdebath-cristofd-endtest | **932.75** | different | different | different | different | different | 1,022.58 |
| rdebath-cristofd-misctest | **940.88** | different | 975.92 | 963.75 | 950.75 | 976.12 | 1,027.96 |
| rdebath-div10 | **928.58** | 957.58 | 958.71 | 958.62 | 949.54 | 970.75 | 995.79 |
| rdebath-fibint | **1,342.21** | 1,664.17 | 1,509.96 | 1,681.00 | 1,851.83 | 5,323.12 | 2,211.54 |
| rdebath-hellbox-103 | **942.83** | 978.46 | 984.75 | 975.08 | 966.71 | 991.83 | 1,047.21 |
| rdebath-hello_ | **937.42** | 956.67 | 972.29 | 959.46 | 947.67 | 978.50 | 1,006.71 |
| rdebath-md5.gw | **936.67** | 966.12 | 970.96 | 973.29 | 964.04 | 981.75 | 1,032.62 |
| rdebath-md5.hw | **924.04** | different | 964.33 | 964.04 | 946.38 | 974.71 | 1,026.62 |
| rdebath-mul10 | **921.25** | 942.92 | 947.83 | 943.58 | 936.62 | 959.62 | 986.62 |
| rdebath-numwarp | **988.04** | 1,051.88 | 1,040.38 | 1,040.42 | different | 1,071.12 | 1,170.04 |
| rdebath-oobrain | **1,084.50** | 1,854.92 | 1,240.00 | 1,910.33 | 2,497.92 | 1,536.75 | 2,441.58 |
| rdebath-squaresums | **995.42** | 1,004.83 | 1,004.67 | 1,003.17 | 1,012.33 | 1,934.29 | 1,076.83 |
| rdebath-too-slow | **939.29** | 994.88 | 981.42 | 990.79 | different | crash | 1,046.67 |
| rdebath-txtbf | **2,052.71** | timeout | 9,611.96 | 4,233.67 | timeout | 9,554.50 | 8,538.58 |
| rdebath-utm | **2,353.12** | 4,557.08 | 3,320.88 | 4,939.38 | 4,446.29 | 4,321.04 | 4,203.79 |
| rdebath-varia | **927.08** | 951.71 | 955.79 | 945.79 | 937.67 | 969.75 | 988.83 |
| sange-196 | **1,029.46** | 1,075.25 | 1,059.96 | 1,081.08 | different | 1,100.12 | 1,182.83 |
| sange-196-commented | **1,031.08** | error | 1,063.42 | 1,111.12 | different | 1,114.38 | 1,208.92 |
| sange-2d_table | **937.00** | 980.21 | 974.33 | 987.50 | 986.21 | 985.96 | 1,057.04 |
| sange-666 | **932.04** | 954.12 | 967.75 | 956.58 | 937.29 | 969.75 | 994.50 |
| sange-99botles | **1,186.33** | crash | 1,445.83 | 1,284.50 | 1,482.38 | 1,627.75 | 1,577.79 |
| sange-BFI | **1,520.54** | 2,371.62 | 2,029.75 | 2,405.42 | 2,580.83 | 8,276.92 | 2,519.92 |
| sange-HELLOUM | **940.17** | 956.25 | 969.04 | 960.21 | 947.67 | 978.25 | 1,002.17 |
| sange-PI16 | **1,384.12** | 2,118.96 | 10,990.83† | 2,318.38 | 13,210.00† | 23,850.42† | 2,485.04 |
| sange-QUINEBF1 | **950.50** | 1,095.79 | 1,104.12 | 997.50 | 994.21 | 1,015.62 | 1,075.62 |
| sange-QUINEBF2 | **976.71** | 1,060.00 | 1,074.04 | 1,085.92 | 1,097.79 | 1,117.21 | 1,257.75 |
| sange-QUINEBF3 | **983.21** | 1,174.71 | 1,173.54 | 1,180.83 | 1,266.58 | 1,249.50 | 1,379.92 |
| sange-beer | **1,111.00** | 1,219.12 | 1,317.71 | 1,222.00 | 1,248.46 | 1,446.42 | 1,536.79 |
| sange-bockbeer | **1,021.08** | 1,178.04 | 1,267.12 | 1,185.04 | 1,211.96 | 1,321.25 | 1,463.42 |
| sange-cat | **1,515.12** | crash | crash | 3,004.88 | crash | 5,563.75 | 5,715.12 |
| sange-cat2 | **1,434.38** | timeout | timeout | timeout | timeout | timeout | 5,727.17 |
| sange-char | **927.21** | 955.17 | timeout | 959.25 | 941.08 | 972.54 | 1,020.83 |
| sange-css-brainfuck | **983.50** | error | 1,085.88 | 1,232.29 | different | 1,147.75 | 2,004.17 |
| sange-fibo7 | **926.29** | 957.92 | 961.25 | 960.96 | 950.54 | 969.79 | 1,024.62 |
| sange-gameoflife | **9,056.29** | 49,154.46† | 51,356.75† | 48,873.67† | 53,069.92† | 61,138.54† | 44,604.04† |
| sange-hanoi | **3,046.04** | 6,449.96 | 45,183.08† | 7,298.58 | 49,164.96† | 6,191.33 | 11,598.58† |
| sange-hello2 | **928.29** | 953.21 | 961.88 | 957.00 | 942.08 | 974.42 | 994.79 |
| sange-hello3 | **927.54** | 949.21 | 962.62 | 950.12 | 938.00 | 968.12 | 993.83 |
| sange-hello_world | **926.75** | 946.21 | 959.42 | 950.29 | 936.38 | 967.17 | 992.67 |
| sange-hellom | **924.46** | 949.46 | 956.42 | 947.00 | 934.88 | 962.50 | 988.67 |
| sange-jb-quine | **1,256.17** | 1,591.92 | 1,969.17 | 1,994.12 | 2,020.04 | 2,026.79 | 2,195.92 |
| sange-mul | **924.71** | 944.71 | 949.08 | 943.38 | 933.00 | 960.29 | 989.42 |
| sange-numwarp | **964.54** | 1,014.08 | 1,002.50 | 1,008.67 | different | 1,024.29 | 1,144.46 |
| sange-oobrain | **1,083.54** | 1,788.96 | 1,250.29 | 1,936.79 | 2,607.33 | 1,539.75 | 2,471.96 |
| sange-quine-bock | **1,931.79** | 3,331.08 | 4,875.96 | 4,983.29 | 5,054.79 | 5,231.62 | 5,165.04 |
| sange-quine410 | **979.58** | 1,035.50 | 1,093.25 | 1,086.29 | 1,075.50 | 1,107.58 | 1,152.92 |
| sange-quine414 | **978.08** | 1,039.62 | 1,099.42 | 1,089.79 | 1,083.62 | 1,112.29 | 1,156.12 |
| sange-quine505 | **968.62** | 1,015.17 | 1,057.17 | 1,051.96 | 1,046.33 | 1,070.71 | 1,125.33 |
| sange-quinebf | **955.46** | 1,153.83 | 1,217.42 | 993.88 | 1,832.88 | 1,177.46 | 1,190.62 |
| sange-rev | **1,601.79** | crash | crash | 3,006.33 | crash | 5,566.08 | 5,697.88 |
| sange-ryan-beer | **1,012.71** | 1,153.88 | 1,261.58 | 1,165.38 | 1,165.88 | 1,280.42 | 1,368.71 |
| sange-ryanquine | **1,189.50** | 2,758.29 | 3,368.79 | 4,275.92 | 4,664.62 | 5,013.54 | 2,725.12 |
| sange-selfportrait | **3,028.96** | 5,954.25 | different | 11,221.33† | 11,593.96† | 11,371.79† | 11,449.92† |
| sange-triangle | **965.29** | 1,013.71 | 1,020.17 | 1,018.25 | 1,020.08 | 1,044.71 | 1,108.04 |
| sange-varia | **929.00** | 950.17 | 958.17 | 949.79 | 943.12 | 970.96 | 986.71 |
| sange-yapi | **1,096.12** | 1,648.96 | 1,350.58 | 1,438.79 | 1,468.42 | 1,633.79 | 1,506.67 |

</details>

<details>
<summary>bropt through mdl (µs)</summary>

| Program | turbofuck | bropt | brust | bfrs | rbf | bfit | mdl |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-bench | **1,055.33** | 17,295.58† | 113,194.79† | 172,410.42† | 100,998.88† | 431,141.75† | 202,348.25† |
| cristofani-392quine | **978.42** | 1,248.25 | 1,235.17 | 1,241.96 | 1,224.88 | 1,526.42 | 1,818.50 |
| cristofani-400quine | **977.08** | 1,251.25 | 1,242.67 | 1,243.96 | 1,230.17 | 1,541.54 | 1,845.12 |
| cristofani-chessboard | **1,067.58** | 1,391.54 | 1,353.54 | 1,405.54 | 1,313.00 | 1,282.00 | 1,441.71 |
| cristofani-dquine | **957.04** | 1,182.62 | 1,154.25 | 1,161.62 | 1,122.67 | 1,344.62 | 1,170.38 |
| cristofani-head | **936.71** | 1,137.04 | 1,119.92 | 1,130.08 | 1,084.92 | 1,161.12 | 1,136.83 |
| cristofani-jabh | **937.42** | 1,133.33 | 1,116.88 | 1,121.17 | 1,077.67 | 1,083.04 | 1,122.71 |
| cristofani-life | **1,343.25** | 2,104.00 | 2,315.42 | 2,331.33 | 2,201.17 | 2,322.71 | 4,070.12 |
| cristofani-sierpinski | **963.04** | 1,176.92 | 1,169.04 | 1,175.25 | 1,120.71 | 1,218.33 | 1,194.79 |
| cristofani-squares | **1,067.67** | 1,316.71 | 1,375.04 | 1,457.12 | 1,386.25 | 1,598.08 | 1,573.50 |
| cristofani-tictactoe | **3,239.71** | 6,231.29 | 7,513.25 | 7,285.33 | 9,127.17 | 14,800.96† | 21,238.75† |
| cristofani-xmastree | **964.62** | 1,235.67 | 1,216.25 | 1,213.83 | 1,145.25 | crash | crash |
| fabian-abc | **949.75** | 1,171.21 | 1,136.12 | 1,152.67 | 1,095.96 | 1,099.83 | 1,143.79 |
| fabian-asciiart | **1,145.58** | 1,720.17 | 1,705.83 | 1,952.08 | 1,678.71 | timeout | crash |
| fabian-awib | **3,568.08** | 6,964.46 | 6,690.04 | 10,872.42† | 7,341.58 | 17,536.25† | crash |
| fabian-bench-2 | **1,048.04** | 17,960.50† | 113,529.75† | 170,441.67† | 101,116.96† | 425,621.46† | 200,473.38† |
| fabian-busy-beaver | **3,041.79** | 45,293.08† | 45,428.42† | 48,174.29† | 66,017.12† | 185,514.54† | 363,172.79† |
| fabian-cat-3 | **1,434.33** | 4,050.58 | crash | crash | 2,917.79 | crash | crash |
| fabian-cell-size-4 | **977.42** | 1,447.46 | 1,283.29 | 1,393.42 | 1,228.21 | 1,140.62 | 1,212.17 |
| fabian-cell-size-5 | **952.96** | 1,210.54 | 1,162.29 | 1,191.67 | 1,120.38 | 1,098.58 | 1,149.50 |
| fabian-hanoi-opt | **2,874.54** | 6,843.50 | 7,569.12 | 13,442.50† | 11,025.67† | 84,186.38† | 15,217.08† |
| fabian-hello | **935.33** | 1,124.00 | 1,106.54 | 1,118.08 | 1,074.42 | 1,081.58 | 1,119.83 |
| fabian-hello-short | **932.17** | 1,117.96 | 1,106.88 | 1,113.67 | 1,070.04 | 1,077.00 | 1,115.17 |
| fabian-order | **976.21** | 1,339.38 | 1,269.00 | 1,553.88 | 1,176.92 | crash | crash |
| fabian-packbits | **924.25** | 1,105.67 | 1,097.33 | 1,105.33 | 1,066.29 | 1,067.46 | 1,104.00 |
| fabian-password-vault | **972.38** | 1,527.33 | 1,329.58 | 2,539.58 | 1,842.79 | different | crash |
| fabian-power | **923.50** | 1,109.38 | 1,095.79 | 1,101.21 | 1,062.33 | 1,064.83 | 1,101.83 |
| fabian-prttab | **943.96** | different | different | 1,197.08 | 1,148.67 | 1,102.54 | different |
| fabian-quine-540 | **970.58** | 1,269.29 | 1,255.92 | 1,261.71 | 1,258.33 | 1,641.33 | 2,020.46 |
| fabian-squares | **1,115.12** | 1,409.88 | 1,516.71 | 1,640.21 | 1,552.75 | 1,906.21 | 1,841.54 |
| frerich-bottles-101 | **1,002.29** | 1,586.83 | 1,535.33 | 1,535.17 | 1,371.21 | 1,175.46 | 1,591.62 |
| frerich-hello | **926.96** | 1,115.12 | 1,103.21 | 1,110.42 | 1,067.58 | 1,076.42 | 1,111.71 |
| lukad-loops | **1,025.54** | 1,243.29 | 11,199.50† | 17,698.33† | 13,518.21† | 10,844.08† | 22,763.08† |
| lukad-mulrun | 1,059.00 | 11,673.12† | 14,362.25† | 20,783.92† | 18,997.67† | 956,497.88† | 29,009.79† |
| lukad-scan | **1,056.29** | 1,895.54 | 1,720.67 | 1,703.00 | 7,091.96 | 3,151.92 | 4,830.46 |
| lukad-writes | **3,757.75** | 16,862.42† | 17,285.38† | 12,769.42† | 8,530.75 | 4,499.62 | 19,801.46† |
| lukad-writes_nl | **3,745.62** | 389,239.17† | 389,970.38† | 385,984.75† | 371,166.54† | 4,480.46 | 387,183.79† |
| pablojorge-bizzfuzz | **961.12** | 1,270.08 | 1,258.88 | 1,255.62 | 1,194.38 | 1,169.12 | 1,306.33 |
| pablojorge-test | **920.83** | 1,092.71 | 1,084.88 | 1,098.88 | 1,059.00 | 1,060.00 | 1,100.79 |
| rdebath-Beer | **1,123.88** | 1,714.00 | 1,659.83 | 1,675.71 | 1,513.33 | 2,163.38 | 1,742.75 |
| rdebath-Bench | 986.17 | 1,153.88 | 2,456.71 | 3,285.17 | 2,669.79 | 217,737.75† | 4,364.38 |
| rdebath-BusyBeaver | **3,030.17** | 45,144.29† | 45,595.58† | 48,089.17† | 65,737.25† | 185,649.12† | 362,948.75† |
| rdebath-Cellsize | **964.42** | 1,250.12 | 1,175.58 | 1,213.71 | 1,151.33 | 1,114.88 | 1,167.21 |
| rdebath-Cellsize2 | **964.79** | 1,318.17 | 1,220.33 | 1,319.75 | 1,161.58 | 1,120.83 | 1,179.38 |
| rdebath-Cellsize3 | **945.96** | 1,188.29 | 1,146.71 | 1,164.21 | 1,099.17 | 1,089.75 | 1,142.21 |
| rdebath-Cellsize4 | **969.38** | 1,439.25 | 1,273.83 | 1,378.88 | 1,217.17 | 1,131.92 | 1,205.83 |
| rdebath-Cellsize5 | **941.96** | 1,202.54 | 1,148.88 | 1,178.75 | 1,112.54 | 1,093.62 | 1,140.58 |
| rdebath-Endtest | **933.88** | 1,173.04 | 1,129.62 | 1,159.12 | 1,094.62 | different | crash |
| rdebath-Euler1 | **958.00** | 1,252.17 | 1,183.12 | 1,213.96 | 1,149.46 | 1,354.79 | 1,168.79 |
| rdebath-Euler1-orig | **939.04** | 1,164.00 | 1,128.50 | 1,140.00 | 1,088.67 | 1,329.38 | 1,131.46 |
| rdebath-Euler5 | **1,004.79** | 1,292.12 | 1,239.29 | 1,260.42 | 1,199.79 | 1,258.08 | 1,241.88 |
| rdebath-Euler5-orig | **1,005.62** | 1,230.38 | 1,198.58 | 1,215.92 | 1,163.58 | 1,249.33 | 1,215.21 |
| rdebath-Golden | **3,820.00** | 7,911.50 | 8,771.33 | 10,151.79† | 11,643.46† | 34,060.88† | 38,866.67† |
| rdebath-Hello | **939.08** | 1,128.96 | 1,115.88 | 1,121.21 | 1,078.21 | 1,082.75 | 1,124.50 |
| rdebath-Hello2 | **939.29** | 1,124.12 | 1,114.71 | 1,121.04 | 1,078.96 | 1,084.67 | 1,122.83 |
| rdebath-Kiloseconds | **946.58** | different | different | 1,472.25 | 1,251.46 | different | crash |
| rdebath-LostKng | **6,287.79** | 30,941.25† | 20,235.46† | 55,868.67† | 14,262.38† | 10,356.08† | 8,405.04 |
| rdebath-OptimTease | **1,855.96** | 18,660.46† | 8,515.58 | 152,781.08† | 73,624.17† | crash | crash |
| rdebath-PIdigits | **1,545.04** | 5,774.83 | 6,733.17 | 8,264.92 | 10,929.25† | 13,735.42† | 14,827.25† |
| rdebath-PIdigits-orig | **965.54** | 1,227.12 | 1,191.96 | 1,213.92 | 1,170.46 | 1,179.54 | 1,226.54 |
| rdebath-Precalc | **947.46** | 1,191.71 | 1,149.54 | 1,174.50 | 1,108.71 | 1,097.12 | 1,143.42 |
| rdebath-PrecalcBreak | **947.50** | 1,186.71 | 1,147.25 | 1,165.67 | 1,106.46 | 1,097.12 | 1,143.46 |
| rdebath-Prime2 | **997.96** | 1,442.08 | 1,386.29 | 1,451.12 | 1,393.58 | 1,579.92 | 1,427.17 |
| rdebath-Prttab | **954.42** | different | different | 1,187.08 | 1,161.58 | 1,112.12 | different |
| rdebath-Skiploop | **1,013.33** | 1,645.50 | 1,611.00 | 2,584.12 | 1,203.46 | 1,212.79 | 1,295.04 |
| rdebath-Sorry-needs-16 | **940.88** | 1,151.04 | 1,127.62 | 1,141.42 | 1,090.96 | 1,089.62 | 1,132.50 |
| rdebath-Sorry-needs-32 | **945.50** | 1,149.12 | 1,129.58 | 1,144.12 | 1,090.96 | 1,090.42 | 1,130.17 |
| rdebath-Tribit | **932.46** | 1,142.54 | 1,122.50 | 1,126.96 | 1,079.21 | 1,080.83 | 1,122.25 |
| rdebath-al-count-0 | **929.17** | 1,116.08 | 1,101.42 | 1,106.04 | 1,067.33 | 1,076.21 | 1,111.92 |
| rdebath-bitwidth | **975.33** | 1,365.08 | 1,243.21 | 1,292.54 | 1,215.04 | 1,151.75 | 1,228.62 |
| rdebath-cell-max | **960.17** | 1,188.17 | 1,157.75 | 1,188.96 | 1,117.12 | 1,120.96 | 1,175.42 |
| rdebath-cell-type | **943.79** | 1,157.96 | 1,128.71 | 1,141.21 | 1,087.12 | 1,093.21 | 1,134.12 |
| rdebath-cells100k | **1,077.50** | 1,322.62 | crash | crash | 1,851.12 | crash | 2,102.96 |
| rdebath-cells30k | **998.25** | 1,175.71 | 1,182.67 | 1,251.46 | 1,218.42 | 5,879.46 | 1,334.46 |
| rdebath-chess | **976.83** | 1,353.38 | 1,246.71 | 1,291.29 | 1,140.67 | 1,120.88 | 1,233.17 |
| rdebath-cristofd-30000 | 1,041.62 | 1,246.04 | 1,246.04 | 1,309.75 | crash | 7,285.08 | 1,362.58 |
| rdebath-cristofd-endtest | **932.75** | 1,114.54 | 1,108.62 | 1,114.67 | 1,076.92 | different | crash |
| rdebath-cristofd-misctest | **940.88** | 1,130.17 | 1,117.17 | 1,118.58 | 1,076.54 | 1,086.79 | 1,122.29 |
| rdebath-div10 | **928.58** | 1,122.08 | 1,109.29 | 1,118.21 | 1,072.17 | 1,076.58 | 1,116.71 |
| rdebath-fibint | **1,342.21** | 2,060.25 | 2,218.21 | 2,561.79 | 2,269.42 | 19,468.54† | 2,884.00 |
| rdebath-hellbox-103 | **942.83** | 1,152.71 | 1,134.75 | 1,138.21 | 1,096.21 | 1,088.04 | 1,133.58 |
| rdebath-hello_ | **937.42** | 1,124.00 | 1,117.58 | 1,119.92 | 1,075.83 | 1,082.33 | 1,121.17 |
| rdebath-md5.gw | **936.67** | crash | crash | crash | 1,093.29 | crash | crash |
| rdebath-md5.hw | **924.04** | crash | crash | crash | 1,082.04 | crash | crash |
| rdebath-mul10 | **921.25** | 1,112.62 | 1,097.25 | 1,105.04 | 1,062.38 | 1,064.71 | 1,102.67 |
| rdebath-numwarp | **988.04** | 1,279.00 | 1,236.62 | 1,262.75 | 1,177.08 | 1,183.42 | 1,258.54 |
| rdebath-oobrain | **1,084.50** | 1,846.96 | 1,687.92 | 2,065.92 | 1,623.12 | 1,448.12 | 1,633.75 |
| rdebath-squaresums | **995.42** | 1,182.58 | 1,160.88 | 1,195.92 | 1,133.42 | 3,246.29 | 1,200.42 |
| rdebath-too-slow | **939.29** | 1,151.38 | 1,127.75 | 1,143.33 | 1,090.83 | 1,088.50 | 1,129.79 |
| rdebath-txtbf | **2,052.71** | 6,669.25 | 6,680.62 | 6,075.83 | 4,710.42 | timeout | crash |
| rdebath-utm | **2,353.12** | 4,859.67 | 6,064.33 | 6,682.83 | 7,035.71 | 9,597.17 | 10,569.88† |
| rdebath-varia | **927.08** | 1,120.25 | 1,108.04 | 1,115.50 | 1,066.58 | 1,068.50 | 1,111.75 |
| sange-196 | **1,029.46** | 1,285.79 | 1,246.33 | 1,285.29 | 1,203.25 | 1,725.00 | 1,291.54 |
| sange-196-commented | **1,031.08** | 1,291.04 | 1,259.50 | 1,288.42 | 1,208.92 | 1,730.46 | 1,298.50 |
| sange-2d_table | **937.00** | 1,143.79 | 1,124.12 | 1,135.54 | 1,082.58 | 1,083.96 | 1,126.88 |
| sange-666 | **932.04** | 1,114.46 | 1,106.88 | 1,112.12 | 1,074.75 | 1,084.96 | 1,118.92 |
| sange-99botles | **1,186.33** | 1,807.96 | 1,919.25 | 2,005.04 | 1,802.75 | 1,842.92 | 2,230.54 |
| sange-BFI | **1,520.54** | 2,671.04 | 2,908.00 | 4,039.88 | 3,200.71 | 55,727.46† | 4,695.96 |
| sange-HELLOUM | **940.17** | 1,128.96 | 1,111.83 | 1,117.42 | 1,078.58 | 1,083.00 | 1,119.58 |
| sange-PI16 | **1,384.12** | 18,553.04† | 18,482.42† | 24,238.75† | 19,741.79† | 52,452.50† | 36,266.54† |
| sange-QUINEBF1 | **950.50** | 1,171.79 | 1,147.38 | 1,157.50 | 1,105.46 | 1,205.46 | 1,154.62 |
| sange-QUINEBF2 | **976.71** | 1,263.88 | 1,223.12 | 1,236.46 | 1,202.96 | 1,166.33 | 1,235.46 |
| sange-QUINEBF3 | **983.21** | 1,314.17 | 1,296.92 | 1,329.12 | 1,166.08 | 1,207.46 | 1,302.29 |
| sange-beer | **1,111.00** | 1,702.46 | 1,648.42 | 1,660.75 | 1,498.71 | 2,159.54 | 1,729.62 |
| sange-bockbeer | **1,021.08** | 1,642.25 | 1,590.17 | 1,581.58 | 1,476.50 | 1,265.08 | 1,596.79 |
| sange-cat | **1,515.12** | 4,042.92 | crash | crash | 3,368.83 | crash | crash |
| sange-cat2 | **1,434.38** | 4,058.46 | 4,006.79 | 3,455.12 | 2,657.92 | timeout | crash |
| sange-char | **927.21** | different | different | 1,109.67 | 1,070.79 | 1,079.04 | different |
| sange-css-brainfuck | **983.50** | 1,732.33 | 1,608.00 | 1,727.96 | 1,502.62 | different | crash |
| sange-fibo7 | **926.29** | different | different | 1,120.12 | 1,074.42 | 1,088.12 | different |
| sange-gameoflife | **9,056.29** | 48,631.88† | 48,650.29† | 110,280.38† | 85,653.92† | 4,886,837.17† | 115,828.62† |
| sange-hanoi | **3,046.04** | 8,233.71 | 83,494.50† | 151,674.00† | 81,231.79† | 3,523,418.00† | 174,115.17† |
| sange-hello2 | **928.29** | 1,118.46 | 1,108.54 | 1,114.58 | 1,068.62 | 1,073.83 | 1,113.83 |
| sange-hello3 | **927.54** | 1,113.67 | 1,102.88 | 1,111.83 | 1,063.88 | 1,073.42 | 1,108.62 |
| sange-hello_world | **926.75** | 1,112.75 | 1,106.54 | 1,110.88 | 1,066.54 | 1,073.38 | 1,107.21 |
| sange-hellom | **924.46** | 1,112.42 | 1,099.08 | 1,108.71 | 1,064.12 | 1,070.96 | 1,108.50 |
| sange-jb-quine | **1,256.17** | 2,187.00 | 2,183.58 | 2,187.29 | 2,464.04 | 4,649.88 | 6,974.79 |
| sange-mul | **924.71** | 1,108.75 | 1,098.08 | 1,107.96 | 1,060.79 | 1,067.50 | 1,105.88 |
| sange-numwarp | **964.54** | 1,233.88 | 1,175.79 | 1,226.54 | 1,130.71 | 1,124.71 | 1,180.33 |
| sange-oobrain | **1,083.54** | 1,847.12 | 1,685.42 | 2,078.12 | 1,624.58 | 1,455.62 | 1,640.12 |
| sange-quine-bock | **1,931.79** | 5,351.46 | 5,359.67 | 5,625.62 | 6,911.67 | 18,700.83† | 30,200.33† |
| sange-quine410 | **979.58** | 1,249.46 | 1,244.75 | 1,246.58 | 1,239.46 | 1,562.58 | 1,874.83 |
| sange-quine414 | **978.08** | 1,255.96 | 1,249.79 | 1,254.17 | 1,245.00 | 1,575.50 | 1,893.92 |
| sange-quine505 | **968.62** | 1,229.92 | 1,205.79 | 1,213.17 | 1,183.88 | 1,364.58 | 1,566.38 |
| sange-quinebf | **955.46** | 1,369.25 | 1,357.75 | 1,389.67 | 1,439.42 | 1,353.21 | 1,691.25 |
| sange-rev | **1,601.79** | 4,087.46 | crash | crash | 3,365.08 | crash | crash |
| sange-ryan-beer | **1,012.71** | 1,568.08 | 1,551.00 | 1,536.62 | 1,473.21 | 1,197.00 | 1,658.75 |
| sange-ryanquine | **1,189.50** | 4,853.12 | 5,002.83 | 3,767.88 | 2,263.54 | 5,756.58 | 10,926.12† |
| sange-selfportrait | **3,028.96** | 11,665.00† | 12,026.75† | 12,398.42† | crash | 43,663.92† | 72,158.33† |
| sange-triangle | **965.29** | 1,192.88 | 1,177.38 | 1,182.50 | 1,129.58 | 1,156.96 | 1,200.92 |
| sange-varia | **929.00** | 1,130.04 | 1,108.04 | 1,123.00 | 1,074.50 | 1,071.88 | 1,112.67 |
| sange-yapi | **1,096.12** | 1,650.88 | 1,775.21 | 1,853.58 | 2,041.92 | 2,332.71 | 2,519.71 |

</details>

### Repeat of close or slower programs

2027-01-01 · one warm-up and 1,001 timed runs · [Raw nanoseconds](recheck.csv) · [How to repeat](README.md#repeat-close-comparisons)

This separate check used only the nearest competitors from the full run. turbofuck had the lowest median on **32 of 32** programs. The gap was within 2% on 8 programs. The full results above keep their original samples.

| Program | turbofuck (µs) | Fastest rival | Rival (µs) | Result |
| --- | ---: | --- | ---: | --- |
| 3c1u-bench | 1,007.25 | tritium | 1,039.88 | Ahead |
| cristofani-jabh | 928.33 | bfi | 955.83 | Ahead |
| cristofani-sierpinski | 952.00 | bfi | 982.25 | Ahead |
| cristofani-squares | 1,054.00 | bf-cpp | 1,070.42 | Close |
| fabian-bench-2 | 1,000.92 | tritium | 1,030.92 | Ahead |
| fabian-hello | 923.75 | bfi | 947.54 | Ahead |
| fabian-hello-short | 925.00 | bfi | 947.21 | Ahead |
| fabian-squares | 1,094.21 | bf-cpp | 1,122.21 | Ahead |
| lukad-loops | 980.88 | tritium | 1,005.83 | Ahead |
| lukad-mulrun | 997.12 | tritium | 1,010.21 | Close |
| pablojorge-test | 919.71 | bfi | 935.12 | Close |
| rdebath-Bench | 951.08 | bf2run | 968.38 | Close |
| rdebath-Euler5-orig | 977.00 | bf-cpp | 997.54 | Ahead |
| rdebath-Hello | 930.54 | bfi | 954.12 | Ahead |
| rdebath-Hello2 | 927.25 | bfi | 952.38 | Ahead |
| rdebath-al-count-0 | 922.67 | bfi | 940.12 | Close |
| rdebath-cells30k | 984.46 | bffsree | 1,008.08 | Ahead |
| rdebath-cristofd-30000 | 1,013.17 | bfi | 1,018.67 | Close |
| rdebath-cristofd-misctest | 920.12 | bfi | 942.83 | Ahead |
| rdebath-hello_ | 917.25 | bfi | 942.67 | Ahead |
| rdebath-mul10 | 908.71 | bfi | 935.54 | Ahead |
| rdebath-squaresums | 981.42 | bf-cpp | 999.83 | Close |
| rdebath-varia | 913.92 | bfi | 940.79 | Ahead |
| sange-666 | 925.12 | bfi | 940.04 | Close |
| sange-HELLOUM | 923.79 | bfi | 946.29 | Ahead |
| sange-char | 919.71 | bfi | 941.42 | Ahead |
| sange-hello2 | 925.42 | bfi | 949.42 | Ahead |
| sange-hello3 | 923.42 | bfi | 947.79 | Ahead |
| sange-hello_world | 919.33 | bfi | 944.33 | Ahead |
| sange-hellom | 916.71 | bfi | 937.42 | Ahead |
| sange-mul | 906.88 | bfi | 927.96 | Ahead |
| sange-varia | 912.50 | bfi | 939.04 | Ahead |

[↑ Back to non-JIT results](#non-jit-results)
