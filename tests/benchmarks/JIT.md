# JIT results

turbofuck [`0abcb1a`](https://github.com/dsretenovic/turbofuck/commit/0abcb1ae76022be7e286fd7a68a8002aa3973179) · Apple M5 Pro · macOS 27.3.1 · arm64

[Standard](#standard) · [Heavy](#heavy) · [Short](#short) · [Repeat](#repeat-of-close-or-slower-programs) · [Program catalog](PROGRAMS.md) · [Goals](README.md#goals) · [Builds and method](README.md#method)

Each row compares unrounded medians for one program. Lower is faster. A rival must pass every output check for its time to count. When none do, the program has no winner. On short programs a difference within 2% of the rival’s time is close. Exact ties are separate.

Expand the tables for every rival’s time or [failure status](README.md#output-checks). **Bold** marks the lowest median across all tables for that program.

## Standard

2027-01-01 · one warm-up and 5 timed runs · [Raw nanoseconds](results-jit.csv)

turbofuck had the lowest median on **15 of 15** programs. On 14, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 234 of 300 program and configuration pairs.

<details>
<summary>Chart of standard programs (ms)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-jit-dark.svg">
  <img alt="JIT medians for 0abcb1a and the fastest matching rival on each standard program, in ms." src="chart-jit-light.svg">
</picture>

</details>

| Program | turbofuck (ms) | Fastest rival | Rival (ms) | Result |
| --- | ---: | --- | ---: | --- |
| Collatz | 244.792 | tritium | 273.961 | Ahead |
| Counter | 2.548 | hpbf | 306.744 | Ahead |
| EasyOpt | 1.738 | cranefack | 2.405 | Ahead |
| Factor | 159.809 | hpbf | 237.696 | Ahead |
| Hanoi | 2.645 | tritium | 10.129 | Ahead |
| Life | 2.811 | tritium | 7.555 | Ahead |
| Long | 1.797 | tritium | 5.778 | Ahead |
| Mandelbrot | 150.673 | tritium | 259.159 | Ahead |
| Prime8 | 4.789 | tritium | 11.879 | Ahead |
| SelfInt | 223.634 | brainmuck | 1,235.373 | Ahead |
| Sudoku | 29.050 | tritium | 103.772 | Ahead |
| awib-0.4 | 3.319 | tritium | 12.306 | Ahead |
| go2bf binary tree | 303.597 | lukad-rbf | 1,944.011 | Ahead |
| go2bf Fibonacci | 454.561 | tritium | 3,415.239 | Ahead |
| go2bf Mandelbrot | 185.652 | tritium | 2,404.923 | Ahead |

<details>
<summary>tritium through easyaspi (ms)</summary>

| Program | turbofuck | tritium | hpbf | lukad-rbf | brainzag | bfzig | easyaspi |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Collatz | **244.792** | 273.961 | 287.199 | 280.359 | 589.976 | 613.296 | 467.066 |
| Counter | **2.548** | 373.955 | 306.744 | 407.559 | 465.844 | 463.482 | 471.676 |
| EasyOpt | **1.738** | 9.453 | 16.829 | 23.153 | 1,713.695 | 1,724.470 | 23.289 |
| Factor | **159.809** | 359.349 | 237.696 | 379.128 | 1,365.559 | 1,416.129 | 398.990 |
| Hanoi | **2.645** | 10.129 | 103.476 | 39.546 | 3,699.100 | 2,929.581 | 35.625 |
| Life | **2.811** | 7.555 | 29.721 | 8.137 | 474.608 | 466.323 | 444.581 |
| Long | **1.797** | 5.778 | 20.147 | 150.780 | 1,175.964 | 1,230.925 | 218.795 |
| Mandelbrot | **150.673** | 259.159 | 319.218 | 277.231 | 556.150 | 523.320 | crash |
| Prime8 | **4.789** | 11.879 | 29.180 | 450.020 | 1,431.368 | 1,416.727 | 1,352.869 |
| SelfInt | **223.634** | 1,287.382 | 1,247.861 | 1,286.195 | 1,276.087 | 1,250.153 | 1,274.214 |
| Sudoku | **29.050** | 103.772 | 284.408 | 144.969 | 1,526.975 | 1,339.128 | 171.369 |
| awib-0.4 | **3.319** | 12.306 | 744.935 | crash | 146.268 | error | different |
| go2bf binary tree | **303.597** | 2,000.416 | 3,659.875 | 1,944.011 | 5,445.186 | 4,073.377 | 3,772.196 |
| go2bf Fibonacci | **454.561** | 3,415.239 | 4,657.435 | 3,429.822 | 4,124.157 | 3,657.049 | 3,713.807 |
| go2bf Mandelbrot | **185.652** | 2,404.923 | 3,520.125 | 2,741.246 | crash | timeout | timeout |

</details>

<details>
<summary>t3tra through cranefack (ms)</summary>

| Program | turbofuck | t3tra | chenzhuoyu | bjit | brainmuck | fucker | cranefack |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Collatz | **244.792** | 781.669 | 559.731 | different | crash | 492.056 | 335.723 |
| Counter | **2.548** | 889.195 | 471.464 | 481.806 | 548.414 | 470.609 | 596.400 |
| EasyOpt | **1.738** | 29.414 | 1,222.069 | 1,731.908 | 1,186.732 | 24.100 | 2.405 |
| Factor | **159.809** | 926.054 | timeout | timeout | 1,263.200 | 445.802 | 364.114 |
| Hanoi | **2.645** | different | 610.536 | 3,005.953 | 86.558 | 41.890 | timeout |
| Life | **2.811** | different | timeout | timeout | 471.152 | 471.398 | 9.081 |
| Long | **1.797** | 220.702 | 858.279 | 1,295.908 | different | 151.620 | different |
| Mandelbrot | **150.673** | 802.546 | 536.456 | 594.902 | 511.682 | 346.791 | 318.018 |
| Prime8 | **4.789** | different | 909.152 | different | 1,404.593 | 1,406.657 | 12.361 |
| SelfInt | **223.634** | error | 1,273.263 | timeout | 1,235.373 | 1,251.821 | 1,384.160 |
| Sudoku | **29.050** | different | timeout | different | 829.887 | 173.046 | timeout |
| awib-0.4 | **3.319** | error | 68.450 | different | crash | timeout | different |
| go2bf binary tree | **303.597** | timeout | timeout | 4,006.897 | 3,928.608 | 3,813.293 | timeout |
| go2bf Fibonacci | **454.561** | timeout | timeout | 3,719.890 | 3,589.518 | 3,559.286 | timeout |
| go2bf Mandelbrot | **185.652** | timeout | timeout | timeout | timeout | timeout | 3,585.763 |

</details>

<details>
<summary>rbfj through hpbf-O1 (ms)</summary>

| Program | turbofuck | rbfj | rodrigodd | bf-jit-rs | rustfuck | brainfly | hpbf-O1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Collatz | **244.792** | 941.458 | 700.248 | 691.694 | different | 1,071.103 | 364.015 |
| Counter | **2.548** | 769.482 | 775.819 | 873.155 | 498.994 | 803.661 | 757.839 |
| EasyOpt | **1.738** | 1,770.933 | 622.772 | 1,194.992 | 610.706 | 2,030.530 | 17.668 |
| Factor | **159.809** | 2,873.914 | 967.864 | 1,497.883 | crash | 1,856.822 | 272.143 |
| Hanoi | **2.645** | 3,972.428 | 186.094 | 87.764 | 40.559 | 4,360.099 | 117.047 |
| Life | **2.811** | 537.082 | 466.435 | 482.815 | crash | 948.346 | 30.884 |
| Long | **1.797** | different | 409.366 | 509.558 | 186.488 | 1,404.761 | 20.618 |
| Mandelbrot | **150.673** | 2,196.199 | 680.422 | 846.981 | 484.339 | 1,285.995 | 412.771 |
| Prime8 | **4.789** | 1,498.376 | 1,373.000 | 1,440.614 | different | 1,644.709 | 31.209 |
| SelfInt | **223.634** | 1,589.729 | 1,766.266 | 2,091.479 | timeout | 1,561.185 | 1,399.822 |
| Sudoku | **29.050** | 5,587.897 | 391.031 | 1,129.788 | different | 2,278.952 | 247.514 |
| awib-0.4 | **3.319** | crash | timeout | crash | different | different | 797.410 |
| go2bf binary tree | **303.597** | timeout | 7,605.183 | 5,085.523 | 3,860.717 | 9,288.332 | 3,298.824 |
| go2bf Fibonacci | **454.561** | 9,521.740 | 7,144.850 | 5,978.596 | 3,572.419 | 7,240.377 | 6,356.841 |
| go2bf Mandelbrot | **185.652** | timeout | timeout | timeout | timeout | timeout | 3,603.543 |

</details>

<details>
<summary>hpbf-O5 through cranefack-O3 (ms)</summary>

| Program | turbofuck | hpbf-O5 | cranefack-O3 |
| --- | ---: | ---: | ---: |
| Collatz | **244.792** | 375.825 | 337.894 |
| Counter | **2.548** | 753.257 | 609.859 |
| EasyOpt | **1.738** | 19.863 | 2.455 |
| Factor | **159.809** | 305.651 | 364.234 |
| Hanoi | **2.645** | 228.703 | timeout |
| Life | **2.811** | 47.129 | 9.348 |
| Long | **1.797** | 29.674 | different |
| Mandelbrot | **150.673** | 522.168 | 317.406 |
| Prime8 | **4.789** | 31.281 | 13.191 |
| SelfInt | **223.634** | 1,473.391 | 1,382.790 |
| Sudoku | **29.050** | 401.865 | different |
| awib-0.4 | **3.319** | 2,025.830 | different |
| go2bf binary tree | **303.597** | 4,426.487 | timeout |
| go2bf Fibonacci | **454.561** | 7,206.488 | timeout |
| go2bf Mandelbrot | **185.652** | 4,162.383 | 3,804.223 |

</details>

[↑ Back to JIT results](#jit-results)

## Heavy

2027-01-01 · one warm-up and 5 timed runs · [Raw nanoseconds](results-jit-heavy.csv)

turbofuck had the lowest median on **36 of 36** programs. On 36, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 549 of 720 program and configuration pairs.

<details>
<summary>Chart of heavy programs (ms)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-jit-heavy-dark.svg">
  <img alt="JIT medians for 0abcb1a and the fastest matching rival on each heavy program, in ms." src="chart-jit-heavy-light.svg">
</picture>

</details>

| Program | turbofuck (ms) | Fastest rival | Rival (ms) | Result |
| --- | ---: | --- | ---: | --- |
| 3c1u-factor | 50.450 | tritium | 107.073 | Ahead |
| cristofani-bsort | 3.033 | tritium | 42.568 | Ahead |
| cristofani-dbf2c | 2.373 | bfzig | 8.164 | Ahead |
| cristofani-dvorak | 7.297 | tritium | 22.021 | Ahead |
| cristofani-e | 55.601 | chenzhuoyu | 72.237 | Ahead |
| cristofani-factorial | 14.555 | hpbf | 37.326 | Ahead |
| cristofani-factorial2 | 3.594 | lukad-rbf | 10.830 | Ahead |
| cristofani-fib | 11.088 | hpbf | 48.082 | Ahead |
| cristofani-golden | 36.379 | chenzhuoyu | 45.568 | Ahead |
| cristofani-isort | 1.917 | tritium | 26.110 | Ahead |
| cristofani-linesort | 4.969 | lukad-rbf | 90.435 | Ahead |
| cristofani-qsort | 1.848 | lukad-rbf | 26.940 | Ahead |
| cristofani-random | 8.614 | lukad-rbf | 10.256 | Ahead |
| cristofani-rot13 | 2.253 | tritium | 19.822 | Ahead |
| cristofani-squares2 | 14.985 | tritium | 98.329 | Ahead |
| cristofani-thuemorse | 10.615 | bfzig | 13.140 | Ahead |
| cristofani-wc | 2.634 | tritium | 8.316 | Ahead |
| fabian-cgbfi | 36.625 | tritium | 59.441 | Ahead |
| fabian-e | 56.712 | chenzhuoyu | 72.738 | Ahead |
| fabian-fib | 10.878 | hpbf | 47.360 | Ahead |
| fabian-insertionsort | 1.413 | tritium | 5.157 | Ahead |
| fabian-mandelbrot-huge | 799.052 | tritium | 1,415.569 | Ahead |
| fabian-mandelbrot-opt | 151.184 | tritium | 270.310 | Ahead |
| fabian-mandelbrot-tiny | 40.937 | tritium | 69.679 | Ahead |
| fabian-mandelbrot-titannic | 61.841 | lukad-rbf | 116.670 | Ahead |
| pablojorge-random | 10.992 | chenzhuoyu | 14.057 | Ahead |
| rdebath-Mandelbrot-extreme | 103.939 | tritium | 183.378 | Ahead |
| rdebath-Mandelbrot-r64 | 128.954 | tritium | 270.037 | Ahead |
| rdebath-Mandelbrot-tiny | 40.351 | tritium | 69.964 | Ahead |
| rdebath-Prime-orig | 4.577 | tritium | 18.316 | Ahead |
| rdebath-Zozotez | 4.682 | rustfuck | 5.348 | Ahead |
| rdebath-al-count-1 | 22.587 | tritium | 48.169 | Ahead |
| rdebath-al-count-3 | 173.234 | hpbf | 294.801 | Ahead |
| sange-bfcl | 12.508 | lukad-rbf | 355.978 | Ahead |
| sange-bfi446 | 68.310 | hpbf | 154.207 | Ahead |
| sange-htmlconv | 2.258 | tritium | 7.442 | Ahead |

<details>
<summary>tritium through easyaspi (ms)</summary>

| Program | turbofuck | tritium | hpbf | lukad-rbf | brainzag | bfzig | easyaspi |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-factor | **50.450** | 107.073 | 111.543 | 112.685 | 366.679 | 379.409 | 119.852 |
| cristofani-bsort | **3.033** | 42.568 | 55.697 | 43.659 | 180.234 | 181.487 | crash |
| cristofani-dbf2c | **2.373** | 15.234 | 83.788 | 32.428 | 130.078 | 8.164 | timeout |
| cristofani-dvorak | **7.297** | 22.021 | 32.296 | 71.385 | 929.410 | 720.778 | timeout |
| cristofani-e | **55.601** | timeout | 154.623 | 153.138 | 84.297 | 791.191 | timeout |
| cristofani-factorial | **14.555** | 44.094 | 37.326 | 47.384 | 141.746 | 152.623 | 143.521 |
| cristofani-factorial2 | **3.594** | 10.834 | 28.235 | 10.830 | 60.423 | 29.051 | 23.130 |
| cristofani-fib | **11.088** | 74.439 | 48.082 | 52.410 | 925.978 | 97.138 | 89.910 |
| cristofani-golden | **36.379** | timeout | 102.934 | 99.717 | 53.234 | 1,645.132 | timeout |
| cristofani-isort | **1.917** | 26.110 | 41.933 | 30.262 | 39.573 | 39.421 | timeout |
| cristofani-linesort | **4.969** | 91.807 | 113.542 | 90.435 | 416.091 | 412.683 | timeout |
| cristofani-qsort | **1.848** | 27.995 | 43.837 | 26.940 | 31.527 | 32.666 | crash |
| cristofani-random | **8.614** | timeout | 24.468 | 10.256 | 11.604 | 219.601 | timeout |
| cristofani-rot13 | **2.253** | 19.822 | 108.928 | 59.211 | 102.742 | 34.224 | timeout |
| cristofani-squares2 | **14.985** | 98.329 | 264.405 | 180.553 | 1,299.296 | 220.729 | 107.454 |
| cristofani-thuemorse | **10.615** | 106.611 | 63.566 | 48.943 | 1,721.645 | 13.140 | 54.037 |
| cristofani-wc | **2.634** | 8.316 | 29.454 | 8.493 | 41.162 | 23.162 | timeout |
| fabian-cgbfi | **36.625** | 59.441 | 96.131 | 60.511 | 95.260 | 96.452 | 76.958 |
| fabian-e | **56.712** | timeout | 156.826 | 155.068 | 84.503 | 796.922 | timeout |
| fabian-fib | **10.878** | 74.037 | 47.360 | 52.854 | 962.383 | 97.283 | 92.890 |
| fabian-insertionsort | **1.413** | 5.157 | 18.073 | 5.800 | 7.333 | 7.451 | timeout |
| fabian-mandelbrot-huge | **799.052** | 1,415.569 | 1,422.177 | 1,526.412 | 2,890.507 | 2,796.050 | crash |
| fabian-mandelbrot-opt | **151.184** | 270.310 | 347.327 | 275.791 | 557.500 | 525.290 | crash |
| fabian-mandelbrot-tiny | **40.937** | 69.679 | 145.425 | 73.240 | 161.560 | 134.173 | crash |
| fabian-mandelbrot-titannic | **61.841** | 308.968 | 179.975 | 116.670 | 264.611 | 218.097 | different |
| pablojorge-random | **10.992** | timeout | 49.912 | 36.016 | 14.222 | 220.745 | timeout |
| rdebath-Mandelbrot-extreme | **103.939** | 183.378 | 243.295 | 195.996 | 445.170 | 365.348 | different |
| rdebath-Mandelbrot-r64 | **128.954** | 270.037 | 330.872 | 288.551 | 573.581 | 533.328 | 335.892 |
| rdebath-Mandelbrot-tiny | **40.351** | 69.964 | 145.841 | 73.762 | 152.232 | 136.205 | crash |
| rdebath-Prime-orig | **4.577** | 18.316 | 31.571 | 446.509 | 1,309.401 | 1,317.263 | 1,249.102 |
| rdebath-Zozotez | **4.682** | 33.858 | 774.465 | 32.012 | 125.601 | 45.360 | 27.373 |
| rdebath-al-count-1 | **22.587** | 48.169 | 52.726 | 54.011 | 61.635 | 61.868 | 61.172 |
| rdebath-al-count-3 | **173.234** | 401.149 | 294.801 | 427.350 | 481.913 | 481.753 | 477.259 |
| sange-bfcl | **12.508** | 365.162 | 437.346 | 355.978 | 448.411 | 431.476 | different |
| sange-bfi446 | **68.310** | 3,996.232 | 154.207 | 4,474.717 | 7,853.137 | 7,430.172 | crash |
| sange-htmlconv | **2.258** | 7.442 | 32.215 | 42.721 | 933.116 | 755.755 | timeout |

</details>

<details>
<summary>t3tra through cranefack (ms)</summary>

| Program | turbofuck | t3tra | chenzhuoyu | bjit | brainmuck | fucker | cranefack |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-factor | **50.450** | 282.254 | timeout | timeout | 337.459 | 129.769 | 112.941 |
| cristofani-bsort | **3.033** | error | 140.175 | different | crash | crash | 45.334 |
| cristofani-dbf2c | **2.373** | error | 116.908 | different | crash | timeout | 35.864 |
| cristofani-dvorak | **7.297** | timeout | 309.939 | different | crash | timeout | 45.680 |
| cristofani-e | **55.601** | stderr | 72.237 | 89.831 | different | 169.901 | 165.411 |
| cristofani-factorial | **14.555** | 83.836 | 98.640 | 150.246 | 131.368 | 132.965 | 44.278 |
| cristofani-factorial2 | **3.594** | 33.048 | 54.016 | 61.508 | 24.582 | 24.959 | 12.506 |
| cristofani-fib | **11.088** | 49.021 | 915.110 | 932.405 | 111.281 | 112.850 | 60.125 |
| cristofani-golden | **36.379** | stderr | 45.568 | 57.430 | stderr | 133.872 | 108.987 |
| cristofani-isort | **1.917** | error | 34.345 | different | crash | timeout | 44.745 |
| cristofani-linesort | **4.969** | error | 399.543 | different | crash | timeout | 99.384 |
| cristofani-qsort | **1.848** | error | 30.009 | different | crash | crash | 34.113 |
| cristofani-random | **8.614** | stderr | 11.544 | 14.203 | different | 12.278 | different |
| cristofani-rot13 | **2.253** | timeout | 73.686 | different | crash | timeout | 23.780 |
| cristofani-squares2 | **14.985** | different | 1,199.591 | 1,311.438 | 220.512 | 227.549 | 195.009 |
| cristofani-thuemorse | **10.615** | stderr | 1,725.884 | 1,663.882 | 72.451 | 45.967 | 74.554 |
| cristofani-wc | **2.634** | error | 17.672 | different | crash | timeout | 9.772 |
| fabian-cgbfi | **36.625** | timeout | 88.207 | timeout | 88.862 | 91.914 | 80.747 |
| fabian-e | **56.712** | stderr | 72.738 | 89.746 | different | 172.618 | 169.301 |
| fabian-fib | **10.878** | 48.729 | 964.205 | 934.661 | 109.571 | 110.824 | 60.120 |
| fabian-insertionsort | **1.413** | error | 6.506 | different | crash | timeout | 9.561 |
| fabian-mandelbrot-huge | **799.052** | 4,299.117 | 2,851.399 | 3,147.824 | 2,691.744 | 1,908.899 | 1,638.627 |
| fabian-mandelbrot-opt | **151.184** | 815.041 | 548.705 | 602.248 | 511.651 | 338.295 | 329.541 |
| fabian-mandelbrot-tiny | **40.937** | 207.073 | 173.919 | 191.861 | 130.285 | 92.486 | 105.991 |
| fabian-mandelbrot-titannic | **61.841** | 946.631 | 251.107 | 270.873 | 210.115 | 141.371 | 150.261 |
| pablojorge-random | **10.992** | stderr | 14.057 | 16.907 | different | 41.302 | different |
| rdebath-Mandelbrot-extreme | **103.939** | 546.960 | 431.587 | 469.395 | 361.786 | 240.075 | 232.650 |
| rdebath-Mandelbrot-r64 | **128.954** | 826.695 | 557.253 | 609.960 | 524.214 | 358.791 | 332.020 |
| rdebath-Mandelbrot-tiny | **40.351** | 207.641 | 138.955 | 154.698 | 131.736 | 92.775 | 105.656 |
| rdebath-Prime-orig | **4.577** | different | 803.103 | timeout | 1,295.462 | 1,301.872 | different |
| rdebath-Zozotez | **4.682** | 70.923 | timeout | different | 43.770 | 35.963 | different |
| rdebath-al-count-1 | **22.587** | 126.809 | 61.351 | 72.067 | 70.097 | 63.563 | 77.442 |
| rdebath-al-count-3 | **173.234** | 999.704 | 482.378 | 559.771 | 550.752 | 489.472 | 618.965 |
| sange-bfcl | **12.508** | timeout | timeout | different | crash | timeout | different |
| sange-bfi446 | **68.310** | error | timeout | different | crash | crash | different |
| sange-htmlconv | **2.258** | timeout | timeout | different | crash | timeout | 12.212 |

</details>

<details>
<summary>rbfj through hpbf-O1 (ms)</summary>

| Program | turbofuck | rbfj | rodrigodd | bf-jit-rs | rustfuck | brainfly | hpbf-O1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-factor | **50.450** | 791.238 | 288.995 | 403.252 | crash | 680.592 | 129.992 |
| cristofani-bsort | **3.033** | crash | 199.372 | error | different | 404.793 | 63.760 |
| cristofani-dbf2c | **2.373** | crash | 123.026 | error | different | 298.538 | 95.628 |
| cristofani-dvorak | **7.297** | crash | 871.328 | error | different | 1,151.567 | 46.169 |
| cristofani-e | **55.601** | 306.229 | 101.723 | different | different | 323.795 | 205.922 |
| cristofani-factorial | **14.555** | 150.705 | 152.681 | 173.953 | different | 381.615 | 40.238 |
| cristofani-factorial2 | **3.594** | 42.107 | 61.887 | 33.937 | different | 280.211 | 34.731 |
| cristofani-fib | **11.088** | 324.455 | 974.943 | 109.967 | different | 1,216.350 | 49.338 |
| cristofani-golden | **36.379** | 134.541 | 57.373 | different | different | 276.218 | 127.915 |
| cristofani-isort | **1.917** | crash | 70.956 | error | different | 261.379 | 47.949 |
| cristofani-linesort | **4.969** | crash | 454.676 | error | different | 628.259 | 142.810 |
| cristofani-qsort | **1.848** | crash | 55.380 | error | different | 252.251 | 52.346 |
| cristofani-random | **8.614** | different | 17.791 | different | different | 227.779 | 27.675 |
| cristofani-rot13 | **2.253** | crash | 75.102 | error | different | 360.475 | 108.185 |
| cristofani-squares2 | **14.985** | 596.021 | 1,058.735 | 143.445 | different | 1,559.753 | 272.241 |
| cristofani-thuemorse | **10.615** | 68.334 | 1,750.069 | 29.765 | different | 2,049.309 | 75.689 |
| cristofani-wc | **2.634** | crash | 17.457 | error | different | 257.515 | 35.799 |
| fabian-cgbfi | **36.625** | 152.396 | 140.939 | 153.408 | timeout | 340.330 | 126.217 |
| fabian-e | **56.712** | 314.575 | 99.897 | different | different | 323.630 | 211.979 |
| fabian-fib | **10.878** | 323.768 | 984.048 | 109.252 | different | 1,294.589 | 47.913 |
| fabian-insertionsort | **1.413** | crash | 11.300 | error | different | 228.174 | 21.601 |
| fabian-mandelbrot-huge | **799.052** | timeout | 3,520.497 | 4,630.214 | 2,554.639 | 3,789.221 | 1,756.868 |
| fabian-mandelbrot-opt | **151.184** | 2,227.388 | 691.960 | 849.611 | 488.185 | 1,140.082 | 490.377 |
| fabian-mandelbrot-tiny | **40.937** | 669.514 | 238.513 | 298.213 | 130.183 | 754.144 | 196.555 |
| fabian-mandelbrot-titannic | **61.841** | 885.191 | 312.605 | 992.204 | different | 952.412 | 226.984 |
| pablojorge-random | **10.992** | different | 21.720 | different | different | 232.055 | 55.994 |
| rdebath-Mandelbrot-extreme | **103.939** | 1,476.712 | 495.869 | 889.766 | different | 1,420.766 | 310.018 |
| rdebath-Mandelbrot-r64 | **128.954** | 2,225.668 | 684.740 | 869.016 | 500.069 | 1,312.127 | 425.925 |
| rdebath-Mandelbrot-tiny | **40.351** | 565.842 | 207.201 | 216.908 | 126.894 | 694.236 | 190.594 |
| rdebath-Prime-orig | **4.577** | 1,387.285 | 1,305.754 | 1,327.751 | timeout | 1,540.093 | 32.583 |
| rdebath-Zozotez | **4.682** | 156.871 | 303.417 | 59.935 | 5.348 | 598.704 | 1,082.197 |
| rdebath-al-count-1 | **22.587** | 102.787 | 128.178 | 126.862 | 63.309 | 298.416 | 92.924 |
| rdebath-al-count-3 | **173.234** | 813.826 | 720.372 | 1,013.768 | 484.914 | 864.312 | 641.282 |
| sange-bfcl | **12.508** | crash | 702.217 | error | different | timeout | 515.347 |
| sange-bfi446 | **68.310** | crash | 7,253.220 | error | different | 7,761.670 | 182.513 |
| sange-htmlconv | **2.258** | crash | 770.577 | error | different | 1,165.518 | 31.810 |

</details>

<details>
<summary>hpbf-O5 through cranefack-O3 (ms)</summary>

| Program | turbofuck | hpbf-O5 | cranefack-O3 |
| --- | ---: | ---: | ---: |
| 3c1u-factor | **50.450** | 170.527 | 113.245 |
| cristofani-bsort | **3.033** | 67.290 | 45.138 |
| cristofani-dbf2c | **2.373** | 131.075 | 38.100 |
| cristofani-dvorak | **7.297** | 58.987 | 47.911 |
| cristofani-e | **55.601** | 254.533 | 165.729 |
| cristofani-factorial | **14.555** | 39.749 | 44.970 |
| cristofani-factorial2 | **3.594** | 52.925 | 12.508 |
| cristofani-fib | **11.088** | 50.125 | 58.445 |
| cristofani-golden | **36.379** | 144.992 | 108.892 |
| cristofani-isort | **1.917** | 52.731 | 44.696 |
| cristofani-linesort | **4.969** | 166.699 | 98.123 |
| cristofani-qsort | **1.848** | 68.042 | 34.282 |
| cristofani-random | **8.614** | 36.194 | different |
| cristofani-rot13 | **2.253** | 222.079 | 24.183 |
| cristofani-squares2 | **14.985** | 278.817 | 194.238 |
| cristofani-thuemorse | **10.615** | 76.371 | 76.047 |
| cristofani-wc | **2.634** | 58.513 | 9.525 |
| fabian-cgbfi | **36.625** | 200.867 | 80.329 |
| fabian-e | **56.712** | 258.157 | 170.206 |
| fabian-fib | **10.878** | 49.669 | 59.480 |
| fabian-insertionsort | **1.413** | 27.364 | 8.461 |
| fabian-mandelbrot-huge | **799.052** | 1,853.641 | 1,637.913 |
| fabian-mandelbrot-opt | **151.184** | 815.503 | 334.611 |
| fabian-mandelbrot-tiny | **40.937** | 311.273 | 105.883 |
| fabian-mandelbrot-titannic | **61.841** | 343.937 | 147.334 |
| pablojorge-random | **10.992** | 64.317 | different |
| rdebath-Mandelbrot-extreme | **103.939** | 421.997 | 227.875 |
| rdebath-Mandelbrot-r64 | **128.954** | 529.923 | 329.543 |
| rdebath-Mandelbrot-tiny | **40.351** | 307.824 | 104.808 |
| rdebath-Prime-orig | **4.577** | 35.480 | 20.539 |
| rdebath-Zozotez | **4.682** | 2,829.268 | different |
| rdebath-al-count-1 | **22.587** | 95.480 | 77.387 |
| rdebath-al-count-3 | **173.234** | 634.484 | 618.387 |
| sange-bfcl | **12.508** | 943.444 | stderr |
| sange-bfi446 | **68.310** | 205.464 | different |
| sange-htmlconv | **2.258** | 50.358 | 12.481 |

</details>

[↑ Back to JIT results](#jit-results)

## Short

2027-01-01 · one warm-up and 251 timed runs, 5 for entries marked † in the expanded tables · [Raw nanoseconds](results-jit-short.csv)

turbofuck had the lowest median on **130 of 132** programs. On 18, its slowest timed run beat every matching rival’s fastest timed run. Rivals passed 2257 of 2640 program and configuration pairs.

**Programs where a rival had a lower median**

| Program | Rival | How much longer turbofuck took | Result |
| --- | --- | ---: | --- |
| rdebath-cell-max | easyaspi | 0.48% | Close |
| lukad-mulrun | tritium | 0.36% | Close |

<details>
<summary>Chart of short programs (µs)</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-jit-short-dark.svg">
  <img alt="JIT medians for 0abcb1a and the fastest matching rival on each short program, in µs." src="chart-jit-short-light.svg">
</picture>

</details>

| Program | turbofuck (µs) | Fastest rival | Rival (µs) | Result |
| --- | ---: | --- | ---: | --- |
| 3c1u-bench | 1,014.04 | tritium | 1,101.42 | Ahead |
| cristofani-392quine | 1,075.46 | easyaspi | 1,140.29 | Ahead |
| cristofani-400quine | 1,069.17 | easyaspi | 1,144.25 | Ahead |
| cristofani-chessboard | 1,185.71 | easyaspi | 1,203.50 | Close |
| cristofani-dquine | 1,113.71 | t3tra | 1,151.75 | Ahead |
| cristofani-head | 1,028.75 | easyaspi | 1,031.17 | Close |
| cristofani-jabh | 1,006.42 | easyaspi | 1,015.75 | Close |
| cristofani-life | 1,389.96 | easyaspi | 1,414.71 | Close |
| cristofani-sierpinski | 1,047.92 | easyaspi | 1,049.71 | Close |
| cristofani-squares | 1,081.17 | t3tra | 1,141.58 | Ahead |
| cristofani-tictactoe | 2,593.25 | tritium | 3,205.46 | Ahead |
| cristofani-xmastree | 1,046.42 | tritium | 1,254.29 | Ahead |
| fabian-abc | 1,018.12 | easyaspi | 1,027.79 | Close |
| fabian-asciiart | 1,160.54 | tritium | 1,551.58 | Ahead |
| fabian-awib | 2,004.88 | lukad-rbf | 4,364.04 | Ahead |
| fabian-bench-2 | 1,048.21 | tritium | 1,137.38 | Ahead |
| fabian-busy-beaver | 3,092.08 | chenzhuoyu | 45,492.96 | Ahead |
| fabian-cat-3 | 1,391.96 | cranefack | 4,275.17 | Ahead |
| fabian-cell-size-4 | 1,037.88 | easyaspi | 1,072.92 | Ahead |
| fabian-cell-size-5 | 1,044.79 | t3tra | 1,133.54 | Ahead |
| fabian-hanoi-opt | 1,881.79 | easyaspi | 3,092.92 | Ahead |
| fabian-hello | 996.08 | easyaspi | 1,012.54 | Close |
| fabian-hello-short | 981.46 | easyaspi | 996.00 | Close |
| fabian-order | 961.54 | lukad-rbf | 1,227.38 | Ahead |
| fabian-packbits | 955.21 | easyaspi | 978.08 | Ahead |
| fabian-password-vault | 967.46 | brainzag | 1,254.79 | Ahead |
| fabian-power | 963.00 | easyaspi | 984.50 | Ahead |
| fabian-prttab | 984.92 | easyaspi | 1,013.62 | Ahead |
| fabian-quine-540 | 1,046.17 | easyaspi | 1,145.42 | Ahead |
| fabian-squares | 1,055.88 | t3tra | 1,148.33 | Ahead |
| frerich-bottles-101 | 1,090.00 | t3tra | 1,178.12 | Ahead |
| frerich-hello | 976.38 | easyaspi | 992.67 | Close |
| lukad-loops | 1,067.42 | tritium | 1,092.21 | Ahead |
| lukad-mulrun | 1,135.75 | tritium | 1,131.67 | Close |
| lukad-scan | 1,025.71 | t3tra | 1,192.42 | Ahead |
| lukad-writes | 2,405.79 | t3tra | 3,415.54 | Ahead |
| lukad-writes_nl | 2,414.62 | t3tra | 3,353.50 | Ahead |
| pablojorge-bizzfuzz | 1,032.50 | easyaspi | 1,035.38 | Close |
| pablojorge-test | 953.96 | easyaspi | 970.50 | Close |
| rdebath-Beer | 1,094.92 | easyaspi | 1,204.50 | Ahead |
| rdebath-Bench | 994.08 | tritium | 1,049.67 | Ahead |
| rdebath-BusyBeaver | 3,048.88 | easyaspi | 44,789.21 | Ahead |
| rdebath-Cellsize | 1,017.54 | easyaspi | 1,045.92 | Ahead |
| rdebath-Cellsize2 | 1,015.42 | easyaspi | 1,034.46 | Close |
| rdebath-Cellsize3 | 991.04 | easyaspi | 1,011.75 | Ahead |
| rdebath-Cellsize4 | 1,000.29 | easyaspi | 1,040.75 | Ahead |
| rdebath-Cellsize5 | 1,017.08 | t3tra | 1,113.67 | Ahead |
| rdebath-Endtest | 999.88 | brainzag | 1,102.79 | Ahead |
| rdebath-Euler1 | 990.33 | easyaspi | 1,012.79 | Ahead |
| rdebath-Euler1-orig | 983.75 | easyaspi | 1,004.67 | Ahead |
| rdebath-Euler5 | 1,022.96 | easyaspi | 1,092.58 | Ahead |
| rdebath-Euler5-orig | 1,040.08 | easyaspi | 1,099.29 | Ahead |
| rdebath-Golden | 3,279.83 | tritium | 6,138.25 | Ahead |
| rdebath-Hello | 965.58 | easyaspi | 983.04 | Close |
| rdebath-Hello2 | 968.75 | easyaspi | 989.92 | Ahead |
| rdebath-Kiloseconds | 963.96 | brainzag | 1,171.08 | Ahead |
| rdebath-LostKng | 6,105.33 | lukad-rbf | 8,108.71 | Ahead |
| rdebath-OptimTease | 1,872.04 | chenzhuoyu | 3,763.62 | Ahead |
| rdebath-PIdigits | 1,261.04 | tritium | 3,181.21 | Ahead |
| rdebath-PIdigits-orig | 1,028.42 | easyaspi | 1,048.92 | Close |
| rdebath-Precalc | 989.67 | easyaspi | 1,011.96 | Ahead |
| rdebath-PrecalcBreak | 997.71 | t3tra | 1,076.25 | Ahead |
| rdebath-Prime2 | 1,039.21 | easyaspi | 1,061.38 | Ahead |
| rdebath-Prttab | 971.58 | easyaspi | 1,002.46 | Ahead |
| rdebath-Skiploop | 1,019.33 | chenzhuoyu | 1,116.71 | Ahead |
| rdebath-Sorry-needs-16 | 973.62 | chenzhuoyu | 1,019.71 | Ahead |
| rdebath-Sorry-needs-32 | 981.88 | chenzhuoyu | 1,025.50 | Ahead |
| rdebath-Tribit | 964.38 | easyaspi | 992.83 | Ahead |
| rdebath-al-count-0 | 960.46 | easyaspi | 984.42 | Ahead |
| rdebath-bitwidth | 1,046.12 | bf-jit-rs | 1,252.42 | Ahead |
| rdebath-cell-max | 1,033.50 | easyaspi | 1,028.58 | Close |
| rdebath-cell-type | 984.17 | brainzag | 1,051.17 | Ahead |
| rdebath-cells100k | 1,137.79 | tritium | 1,280.62 | Ahead |
| rdebath-cells30k | 1,059.33 | easyaspi | 1,062.75 | Close |
| rdebath-chess | 995.96 | easyaspi | 1,049.08 | Ahead |
| rdebath-cristofd-30000 | 1,109.46 | t3tra | 1,139.50 | Ahead |
| rdebath-cristofd-endtest | 947.29 | brainzag | 997.62 | Ahead |
| rdebath-cristofd-misctest | 957.42 | easyaspi | 975.42 | Close |
| rdebath-div10 | 957.12 | easyaspi | 970.67 | Close |
| rdebath-fibint | 1,255.42 | easyaspi | 1,305.62 | Ahead |
| rdebath-hellbox-103 | 973.46 | easyaspi | 994.25 | Ahead |
| rdebath-hello_ | 968.25 | easyaspi | 989.04 | Ahead |
| rdebath-md5.gw | 952.75 | easyaspi | 978.42 | Ahead |
| rdebath-md5.hw | 949.12 | easyaspi | 974.58 | Ahead |
| rdebath-mul10 | 955.38 | easyaspi | 979.25 | Ahead |
| rdebath-numwarp | 1,057.33 | easyaspi | 1,082.46 | Ahead |
| rdebath-oobrain | 1,161.50 | easyaspi | 1,193.38 | Ahead |
| rdebath-squaresums | 1,033.33 | t3tra | 1,089.50 | Ahead |
| rdebath-too-slow | 989.58 | chenzhuoyu | 1,043.83 | Ahead |
| rdebath-txtbf | 1,412.12 | bfzig | 1,958.08 | Ahead |
| rdebath-utm | 1,423.46 | tritium | 2,191.67 | Ahead |
| rdebath-varia | 948.17 | easyaspi | 975.04 | Ahead |
| sange-196 | 1,047.46 | lukad-rbf | 1,281.75 | Ahead |
| sange-196-commented | 1,056.88 | lukad-rbf | 1,282.88 | Ahead |
| sange-2d_table | 973.12 | easyaspi | 998.21 | Ahead |
| sange-666 | 952.83 | easyaspi | 985.50 | Ahead |
| sange-99botles | 1,151.17 | easyaspi | 1,401.42 | Ahead |
| sange-BFI | 1,255.62 | easyaspi | 1,584.83 | Ahead |
| sange-HELLOUM | 949.46 | easyaspi | 977.88 | Ahead |
| sange-PI16 | 1,222.54 | tritium | 2,223.12 | Ahead |
| sange-QUINEBF1 | 1,019.42 | easyaspi | 1,023.58 | Close |
| sange-QUINEBF2 | 1,075.12 | easyaspi | 1,104.46 | Ahead |
| sange-QUINEBF3 | 1,012.21 | t3tra | 1,088.62 | Ahead |
| sange-beer | 1,071.42 | easyaspi | 1,195.75 | Ahead |
| sange-bockbeer | 1,081.33 | easyaspi | 1,204.50 | Ahead |
| sange-cat | 1,311.42 | cranefack-O3 | 4,198.71 | Ahead |
| sange-cat2 | 1,258.58 | bfzig | 1,498.54 | Ahead |
| sange-char | 938.21 | easyaspi | 972.17 | Ahead |
| sange-css-brainfuck | 1,006.88 | bfzig | 1,755.12 | Ahead |
| sange-fibo7 | 960.33 | easyaspi | 984.29 | Ahead |
| sange-gameoflife | 7,324.83 | cranefack | 33,036.54 | Ahead |
| sange-hanoi | 1,823.96 | tritium | 10,239.42 | Ahead |
| sange-hello2 | 954.83 | easyaspi | 976.38 | Ahead |
| sange-hello3 | 950.00 | easyaspi | 975.33 | Ahead |
| sange-hello_world | 958.96 | easyaspi | 986.75 | Ahead |
| sange-hellom | 955.83 | easyaspi | 982.29 | Ahead |
| sange-jb-quine | 1,198.12 | easyaspi | 1,897.38 | Ahead |
| sange-mul | 949.21 | easyaspi | 975.33 | Ahead |
| sange-numwarp | 1,026.92 | easyaspi | 1,037.79 | Close |
| sange-oobrain | 1,150.54 | easyaspi | 1,194.33 | Ahead |
| sange-quine-bock | 1,667.17 | t3tra | 4,851.58 | Ahead |
| sange-quine410 | 1,026.62 | easyaspi | 1,115.71 | Ahead |
| sange-quine414 | 1,021.71 | easyaspi | 1,112.33 | Ahead |
| sange-quine505 | 1,022.50 | easyaspi | 1,078.83 | Ahead |
| sange-quinebf | 1,007.50 | easyaspi | 1,181.00 | Ahead |
| sange-rev | 1,358.50 | cranefack | 4,254.17 | Ahead |
| sange-ryan-beer | 1,074.58 | t3tra | 1,162.25 | Ahead |
| sange-ryanquine | 1,161.21 | easyaspi | 1,735.33 | Ahead |
| sange-selfportrait | 3,032.08 | t3tra | 10,998.75 | Ahead |
| sange-triangle | 1,010.58 | easyaspi | 1,031.12 | Close |
| sange-varia | 955.92 | easyaspi | 982.62 | Ahead |
| sange-yapi | 1,119.08 | tritium | 1,428.04 | Ahead |

<details>
<summary>tritium through easyaspi (µs)</summary>

| Program | turbofuck | tritium | hpbf | lukad-rbf | brainzag | bfzig | easyaspi |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-bench | **1,014.04** | 1,101.42 | 18,006.88† | 27,549.71† | 205,050.25† | 166,721.54† | 16,479.33† |
| cristofani-392quine | **1,075.46** | 1,277.12 | 15,515.92† | 1,343.38 | 1,315.46 | 1,404.71 | 1,140.29 |
| cristofani-400quine | **1,069.17** | 1,294.12 | 17,022.54† | 1,348.00 | 1,323.00 | 1,406.33 | 1,144.25 |
| cristofani-chessboard | **1,185.71** | 1,574.25 | 52,957.29† | 1,443.71 | 2,246.96 | 1,477.54 | 1,203.50 |
| cristofani-dquine | **1,113.71** | 1,303.54 | 17,140.33† | 1,320.96 | 1,700.08 | 1,558.88 | 1,243.08 |
| cristofani-head | **1,028.75** | 1,161.21 | 13,917.21† | 1,393.58 | 1,411.25 | 1,356.83 | 1,031.17 |
| cristofani-jabh | **1,006.42** | 1,149.25 | 16,410.21† | 1,222.71 | 1,055.12 | 1,279.46 | 1,015.75 |
| cristofani-life | **1,389.96** | 1,759.75 | 32,878.25† | 1,897.46 | 4,519.42 | 1,663.21 | 1,414.71 |
| cristofani-sierpinski | **1,047.92** | 1,201.29 | 14,113.54† | 1,263.08 | 1,747.42 | 1,354.54 | 1,049.71 |
| cristofani-squares | **1,081.17** | 1,221.04 | 14,534.71† | 1,336.96 | 1,409.83 | 1,473.96 | 1,222.29 |
| cristofani-tictactoe | **2,593.25** | 3,205.46 | 34,366.33† | 3,294.75 | 3,962.29 | 4,270.54 | 3,661.33 |
| cristofani-xmastree | **1,046.42** | 1,254.29 | 15,089.54† | 1,289.00 | 2,435.54 | 1,322.17 | crash |
| fabian-abc | **1,018.12** | 1,205.08 | 18,400.46† | 1,255.42 | 1,088.21 | 1,307.50 | 1,027.79 |
| fabian-asciiart | **1,160.54** | 1,551.58 | 21,495.08† | 2,046.04 | 9,508.12 | 7,796.17 | timeout |
| fabian-awib | **2,004.88** | 10,895.96† | 896,480.17† | 4,364.04 | 146,078.83† | 11,372.33† | different |
| fabian-bench-2 | **1,048.21** | 1,137.38 | 17,517.92† | 28,348.42† | 195,764.04† | 197,650.67† | 15,854.04† |
| fabian-busy-beaver | **3,092.08** | 45,727.50† | 60,073.42† | 45,621.17† | 45,753.00† | 45,784.96† | 45,561.46† |
| fabian-cat-3 | **1,391.96** | 5,782.92 | 16,332.00† | crash | 60,327.88† | error | crash |
| fabian-cell-size-4 | **1,037.88** | 1,295.92 | 14,709.25† | 1,356.83 | 3,306.75 | 1,444.50 | 1,072.92 |
| fabian-cell-size-5 | **1,044.79** | 1,256.62 | 16,132.83† | 1,281.08 | 1,202.50 | 1,355.79 | different |
| fabian-hanoi-opt | **1,881.79** | 6,419.83 | 120,354.83† | 3,819.25 | 250,948.71† | 51,800.25† | 3,092.92 |
| fabian-hello | **996.08** | 1,131.25 | 14,632.17† | 1,205.71 | 1,038.62 | 1,273.92 | 1,012.54 |
| fabian-hello-short | **981.46** | 1,125.00 | 14,669.38† | 1,195.83 | 1,033.38 | 1,257.71 | 996.00 |
| fabian-order | **961.54** | 1,470.17 | 80,428.88† | 1,227.38 | 48,383.25† | 1,430.67 | timeout |
| fabian-packbits | **955.21** | 1,097.54 | 12,783.96† | 1,171.00 | 1,004.38 | 1,229.83 | 978.08 |
| fabian-password-vault | **967.46** | 4,873.71 | 828,662.17† | 1,284.71 | 1,254.79 | 1,315.54 | different |
| fabian-power | **963.00** | 1,043.12 | 11,850.42† | 1,170.83 | 1,011.96 | 1,232.08 | 984.50 |
| fabian-prttab | **984.92** | 1,394.50 | 64,464.04† | 1,243.67 | 1,431.33 | 1,305.67 | 1,013.62 |
| fabian-quine-540 | **1,046.17** | 1,311.12 | 17,146.08† | 1,338.92 | 1,380.88 | 1,402.17 | 1,145.42 |
| fabian-squares | **1,055.88** | 1,197.96 | 14,512.58† | 1,347.17 | 1,592.33 | 1,533.46 | 1,317.54 |
| frerich-bottles-101 | **1,090.00** | 1,773.46 | 58,944.75† | 1,624.96 | 6,040.17 | 1,392.88 | 1,183.88 |
| frerich-hello | **976.38** | 1,047.50 | 12,846.88† | 1,182.17 | 1,018.83 | 1,243.25 | 992.67 |
| lukad-loops | **1,067.42** | 1,092.21 | 13,975.38† | 6,215.71 | 6,136.25 | 6,331.71 | 5,853.67 |
| lukad-mulrun | 1,135.75 | **1,131.67** | 16,479.42† | 6,693.54 | 513,235.42† | 515,087.33† | 493,720.67† |
| lukad-scan | **1,025.71** | 10,573.71† | 162,385.50† | 1,724.50 | 1,554.54 | 1,800.17 | 1,455.12 |
| lukad-writes | **2,405.79** | 26,087.25† | 23,558.04† | 10,763.88† | 392,161.04† | 3,619.00 | 10,532.71† |
| lukad-writes_nl | **2,414.62** | 26,581.71† | 400,901.08† | 384,409.62† | 388,306.04† | 3,626.62 | 11,444.29† |
| pablojorge-bizzfuzz | **1,032.50** | 1,213.00 | 22,339.92† | 1,292.54 | 1,277.96 | 1,325.58 | 1,035.38 |
| pablojorge-test | **953.96** | 1,017.75 | 11,858.62† | 1,159.38 | 1,003.83 | 1,220.38 | 970.50 |
| rdebath-Beer | **1,094.92** | 1,673.21 | 22,654.12† | 1,630.88 | 6,403.54 | 2,215.42 | 1,204.50 |
| rdebath-Bench | **994.08** | 1,049.67 | 14,096.67† | 1,997.21 | 213,614.67† | 215,465.04† | 1,792.96 |
| rdebath-BusyBeaver | **3,048.88** | 45,059.25† | 59,372.38† | 45,097.79† | 44,838.12† | 45,168.12† | 44,789.21† |
| rdebath-Cellsize | **1,017.54** | 1,256.42 | 16,168.08† | 1,264.21 | 1,243.58 | 1,343.21 | 1,045.92 |
| rdebath-Cellsize2 | **1,015.42** | 1,210.83 | 14,032.83† | 1,273.38 | 3,619.92 | 1,384.67 | 1,034.46 |
| rdebath-Cellsize3 | **991.04** | 1,093.54 | 12,837.46† | 1,210.92 | 1,157.96 | 1,294.50 | 1,011.75 |
| rdebath-Cellsize4 | **1,000.29** | 1,263.38 | 14,368.29† | 1,305.29 | 3,278.12 | 1,402.17 | 1,040.75 |
| rdebath-Cellsize5 | **1,017.08** | 1,229.88 | 16,198.62† | 1,240.04 | 1,169.71 | 1,322.00 | different |
| rdebath-Endtest | **999.88** | 1,251.33 | 18,452.67† | 1,221.79 | 1,102.79 | 1,304.12 | different |
| rdebath-Euler1 | **990.33** | 1,257.58 | 27,544.83† | 1,235.42 | 1,527.67 | 1,458.08 | 1,012.79 |
| rdebath-Euler1-orig | **983.75** | 1,164.42 | 13,144.88† | 1,200.96 | 1,191.00 | 1,412.17 | 1,004.67 |
| rdebath-Euler5 | **1,022.96** | 1,317.38 | 31,219.21† | 1,278.83 | 1,426.33 | 1,403.54 | 1,092.58 |
| rdebath-Euler5-orig | **1,040.08** | 1,298.96 | 17,389.62† | 1,258.17 | 1,142.46 | 1,375.42 | 1,099.29 |
| rdebath-Golden | **3,279.83** | 6,138.25 | 66,193.42† | 6,153.58 | 12,362.17† | 12,333.92† | 10,321.88† |
| rdebath-Hello | **965.58** | 1,110.96 | 14,208.67† | 1,177.00 | 1,020.17 | 1,240.17 | 983.04 |
| rdebath-Hello2 | **968.75** | 1,112.92 | 14,826.50† | 1,185.71 | 1,026.17 | 1,241.33 | 989.92 |
| rdebath-Kiloseconds | **963.96** | 1,935.96 | 219,756.67† | 1,212.54 | 1,171.08 | 1,278.92 | different |
| rdebath-LostKng | **6,105.33** | 67,916.79† | 3,214,740.58† | 8,108.71 | timeout | timeout | crash |
| rdebath-OptimTease | **1,872.04** | 679,234.92† | timeout | 5,481.46 | 915,161.50† | 4,915.42 | crash |
| rdebath-PIdigits | **1,261.04** | 3,181.21 | 25,055.46† | 3,466.88 | 6,988.38 | 6,626.96 | 5,523.17 |
| rdebath-PIdigits-orig | **1,028.42** | 1,230.83 | 21,717.33† | 1,246.96 | 1,114.04 | 1,326.08 | 1,048.92 |
| rdebath-Precalc | **989.67** | 1,096.33 | 13,138.38† | 1,212.12 | 1,090.04 | 1,294.58 | 1,011.96 |
| rdebath-PrecalcBreak | **997.71** | 1,104.62 | 13,817.04† | 1,222.33 | 1,097.83 | 1,294.62 | different |
| rdebath-Prime2 | **1,039.21** | 1,464.46 | 28,207.33† | 1,312.29 | 2,110.83 | 1,590.88 | 1,061.38 |
| rdebath-Prttab | **971.58** | 1,207.92 | 31,309.00† | 1,218.38 | 1,349.21 | 1,278.75 | 1,002.46 |
| rdebath-Skiploop | **1,019.33** | 2,207.88 | 16,497.29† | 1,268.71 | timeout | 1,992.38 | different |
| rdebath-Sorry-needs-16 | **973.62** | 1,058.92 | 14,024.54† | 1,189.12 | 1,053.67 | 1,257.17 | different |
| rdebath-Sorry-needs-32 | **981.88** | 1,061.62 | 13,745.79† | 1,193.50 | 1,057.75 | 1,264.08 | different |
| rdebath-Tribit | **964.38** | 1,107.08 | 13,015.17† | 1,184.71 | 1,028.62 | 1,247.29 | 992.83 |
| rdebath-al-count-0 | **960.46** | 1,087.08 | 12,660.83† | 1,166.17 | 1,011.21 | 1,227.29 | 984.42 |
| rdebath-bitwidth | **1,046.12** | 1,401.62 | 28,867.96† | 1,300.50 | 2,093.46 | 1,384.29 | crash |
| rdebath-cell-max | 1,033.50 | 1,215.88 | 17,653.04† | 1,236.25 | 1,091.29 | 1,309.67 | **1,028.58** |
| rdebath-cell-type | **984.17** | 1,072.79 | 12,649.42† | 1,203.58 | 1,051.17 | 1,275.25 | different |
| rdebath-cells100k | **1,137.79** | 1,280.62 | 14,290.92† | crash | 3,668.92 | error | 3,406.08 |
| rdebath-cells30k | **1,059.33** | 1,200.50 | 13,816.46† | 1,263.96 | 4,041.29 | 4,477.21 | 1,062.75 |
| rdebath-chess | **995.96** | 1,319.96 | 220,751.58† | 1,308.38 | 2,621.67 | 1,347.83 | 1,049.08 |
| rdebath-cristofd-30000 | **1,109.46** | 1,217.21 | 13,719.71† | 1,296.62 | 5,281.79 | 5,502.21 | 5,046.96 |
| rdebath-cristofd-endtest | **947.29** | 1,074.42 | 11,404.46† | 1,151.25 | 997.62 | 1,221.12 | different |
| rdebath-cristofd-misctest | **957.42** | 1,087.25 | 12,291.17† | 1,165.50 | 1,008.83 | 1,231.83 | 975.42 |
| rdebath-div10 | **957.12** | 1,029.62 | 11,553.50† | 1,159.88 | 1,003.75 | 1,226.88 | 970.67 |
| rdebath-fibint | **1,255.42** | 2,111.50 | 50,976.33† | 1,584.29 | 15,423.25† | 13,682.08† | 1,305.62 |
| rdebath-hellbox-103 | **973.46** | 1,132.88 | 14,965.42† | 1,194.67 | 1,026.54 | 1,261.29 | 994.25 |
| rdebath-hello_ | **968.25** | 1,046.50 | 12,525.29† | 1,177.83 | 1,022.00 | 1,248.58 | 989.04 |
| rdebath-md5.gw | **952.75** | 1,107.29 | error | 1,170.88 | 1,018.46 | 1,232.96 | 978.42 |
| rdebath-md5.hw | **949.12** | 1,114.88 | error | 1,166.92 | 1,013.04 | 1,237.21 | 974.58 |
| rdebath-mul10 | **955.38** | 1,027.75 | 11,547.58† | 1,166.38 | 1,008.17 | 1,228.79 | 979.25 |
| rdebath-numwarp | **1,057.33** | 1,314.67 | 38,307.21† | 1,288.42 | 1,589.42 | 1,342.54 | 1,082.46 |
| rdebath-oobrain | **1,161.50** | 2,797.50 | 106,971.17† | 1,560.71 | 28,103.25† | 1,781.54 | 1,193.38 |
| rdebath-squaresums | **1,033.33** | 1,180.21 | 14,989.50† | 1,234.29 | 2,304.08 | 2,516.88 | 2,217.58 |
| rdebath-too-slow | **989.58** | 1,101.25 | 14,356.12† | 1,205.58 | 1,079.83 | 1,279.92 | different |
| rdebath-txtbf | **1,412.12** | 8,436.67 | 19,023.33† | 5,477.25 | 108,575.54† | 1,958.08 | timeout |
| rdebath-utm | **1,423.46** | 2,191.67 | 25,647.83† | 2,461.83 | 2,967.62 | 3,119.42 | 2,545.71 |
| rdebath-varia | **948.17** | 1,017.25 | 11,699.92† | 1,164.54 | 1,002.83 | 1,230.12 | 975.04 |
| sange-196 | **1,047.46** | 1,301.92 | 23,796.67† | 1,281.75 | 1,898.29 | 1,702.25 | different |
| sange-196-commented | **1,056.88** | 1,326.58 | 23,681.96† | 1,282.88 | 1,902.92 | 1,704.88 | different |
| sange-2d_table | **973.12** | 1,162.17 | 16,596.62† | 1,198.29 | 1,037.62 | 1,258.04 | 998.21 |
| sange-666 | **952.83** | 1,030.88 | 11,991.17† | 1,167.54 | 1,010.50 | 1,233.21 | 985.50 |
| sange-99botles | **1,151.17** | 1,671.92 | 22,043.21† | 1,699.62 | 6,137.42 | 1,758.62 | 1,401.42 |
| sange-BFI | **1,255.62** | 2,183.25 | 58,790.62† | 1,921.17 | 37,493.67† | 36,247.79† | 1,584.83 |
| sange-HELLOUM | **949.46** | 1,026.92 | 12,439.54† | 1,164.12 | 1,010.17 | 1,226.83 | 977.88 |
| sange-PI16 | **1,222.54** | 2,223.12 | 28,061.21† | 9,534.21 | 85,150.75† | 29,063.33† | 8,950.58 |
| sange-QUINEBF1 | **1,019.42** | 1,197.58 | 17,604.04† | 1,325.42 | 1,519.42 | 1,399.04 | 1,023.58 |
| sange-QUINEBF2 | **1,075.12** | 1,454.25 | 36,979.21† | 1,325.96 | 3,006.00 | 1,398.50 | 1,104.46 |
| sange-QUINEBF3 | **1,012.21** | 1,470.79 | 17,981.17† | 1,278.62 | 12,965.83† | 1,416.54 | 1,100.58 |
| sange-beer | **1,071.42** | 1,659.67 | 22,287.79† | 1,591.62 | 6,039.62 | 2,196.50 | 1,195.75 |
| sange-bockbeer | **1,081.33** | 1,669.04 | 33,515.33† | 1,613.12 | 5,808.08 | 1,480.17 | 1,204.50 |
| sange-cat | **1,311.42** | 5,723.79 | 15,742.25† | crash | 52,915.29† | error | crash |
| sange-cat2 | **1,258.58** | 5,580.25 | 15,654.62† | 37,860.96† | 60,947.58† | 1,498.54 | timeout |
| sange-char | **938.21** | 1,069.92 | 12,237.38† | 1,152.12 | 1,078.21 | 1,215.00 | 972.17 |
| sange-css-brainfuck | **1,006.88** | 2,176.12 | 46,789.04† | 2,561.42 | 4,576.79 | 1,755.12 | different |
| sange-fibo7 | **960.33** | 1,101.58 | 12,834.96† | 1,177.29 | 1,022.04 | 1,244.00 | 984.29 |
| sange-gameoflife | **7,324.83** | 39,613.92† | 47,232.17† | 40,715.54† | 3,255,212.75† | 3,227,867.67† | 3,091,363.62† |
| sange-hanoi | **1,823.96** | 10,239.42† | 102,133.21† | 39,221.96† | 3,654,179.12† | 2,889,448.71† | 35,271.04† |
| sange-hello2 | **954.83** | 1,034.92 | 12,572.50† | 1,163.12 | 1,010.12 | 1,237.62 | 976.38 |
| sange-hello3 | **950.00** | 1,035.12 | 12,615.50† | 1,164.25 | 1,009.17 | 1,232.21 | 975.33 |
| sange-hello_world | **958.96** | 1,040.50 | 12,519.29† | 1,170.33 | 1,016.58 | 1,243.25 | 986.75 |
| sange-hellom | **955.83** | 1,035.58 | 12,523.71† | 1,170.79 | 1,015.46 | 1,238.08 | 982.29 |
| sange-jb-quine | **1,198.12** | 2,318.38 | 28,936.62† | 2,127.83 | 3,827.00 | 2,138.29 | 1,897.38 |
| sange-mul | **949.21** | 1,023.46 | 11,630.67† | 1,162.75 | 1,002.54 | 1,224.67 | 975.33 |
| sange-numwarp | **1,026.92** | 1,273.75 | 28,196.79† | 1,241.88 | 1,224.21 | 1,305.79 | 1,037.79 |
| sange-oobrain | **1,150.54** | 2,766.25 | 109,444.96† | 1,555.58 | 28,398.25† | 1,773.04 | 1,194.33 |
| sange-quine-bock | **1,667.17** | 5,313.88 | 31,621.54† | 5,186.83 | 7,130.12 | 5,522.67 | 5,046.38 |
| sange-quine410 | **1,026.62** | 1,258.25 | 17,025.67† | 1,308.25 | 1,299.46 | 1,374.00 | 1,115.71 |
| sange-quine414 | **1,021.71** | 1,255.88 | 17,165.62† | 1,307.21 | 1,303.17 | 1,368.92 | 1,112.33 |
| sange-quine505 | **1,022.50** | 1,231.42 | 18,098.71† | 1,274.38 | 1,314.29 | 1,345.29 | 1,078.83 |
| sange-quinebf | **1,007.50** | 1,266.50 | 16,995.04† | 1,380.54 | 1,443.79 | 1,447.88 | 1,181.00 |
| sange-rev | **1,358.50** | 5,752.42 | 15,980.62† | crash | 52,259.38† | error | crash |
| sange-ryan-beer | **1,074.58** | 1,543.79 | 28,690.08† | 1,607.67 | 5,285.79 | 1,356.29 | 1,182.83 |
| sange-ryanquine | **1,161.21** | 2,052.12 | 25,540.21† | 2,253.67 | 2,820.58 | 2,158.42 | 1,735.33 |
| sange-selfportrait | **3,032.08** | 11,340.17† | 49,905.46† | 11,336.12† | 15,670.75† | 12,222.33† | different |
| sange-triangle | **1,010.58** | 1,201.96 | 14,796.71† | 1,236.08 | 1,691.25 | 1,299.79 | 1,031.12 |
| sange-varia | **955.92** | 1,023.83 | 11,680.50† | 1,175.08 | 1,009.67 | 1,240.17 | 982.62 |
| sange-yapi | **1,119.08** | 1,428.04 | 22,139.96† | 1,464.83 | 1,702.50 | 1,852.54 | 1,492.46 |

</details>

<details>
<summary>t3tra through cranefack (µs)</summary>

| Program | turbofuck | t3tra | chenzhuoyu | bjit | brainmuck | fucker | cranefack |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-bench | **1,014.04** | 38,084.96† | 98,728.12† | 105,429.54† | 23,528.88† | 25,474.42† | different |
| cristofani-392quine | **1,075.46** | 1,166.33 | 1,297.96 | 1,960.42 | 1,331.62 | 2,025.75 | 2,095.33 |
| cristofani-400quine | **1,069.17** | 1,172.17 | 1,300.46 | 1,975.21 | 1,334.62 | 2,019.62 | 2,118.75 |
| cristofani-chessboard | **1,185.71** | error | 2,227.17 | different | 1,501.00 | 2,233.71 | 4,545.12 |
| cristofani-dquine | **1,113.71** | 1,151.75 | 1,650.17 | 2,388.62 | 1,459.08 | 2,131.12 | 5,647.62 |
| cristofani-head | **1,028.75** | 1,052.00 | 1,241.58 | different | 1,218.38 | 1,887.08 | 1,525.79 |
| cristofani-jabh | **1,006.42** | 1,050.38 | 1,033.88 | 1,708.29 | 1,205.33 | 1,887.25 | 1,808.08 |
| cristofani-life | **1,389.96** | 1,562.29 | 4,637.92 | crash | 1,913.54 | 2,618.71 | 5,090.08 |
| cristofani-sierpinski | **1,047.92** | 1,074.00 | 1,622.04 | 2,404.58 | 1,262.79 | 1,942.88 | 2,128.00 |
| cristofani-squares | **1,081.17** | 1,141.58 | 1,350.58 | 2,062.50 | 1,463.38 | 2,171.08 | 1,911.50 |
| cristofani-tictactoe | **2,593.25** | error | 3,837.29 | timeout | 4,280.83 | 4,918.00 | 6,815.17 |
| cristofani-xmastree | **1,046.42** | error | different | different | crash | crash | 1,845.83 |
| fabian-abc | **1,018.12** | 1,083.79 | 1,053.00 | timeout | 1,239.92 | 1,932.00 | 2,167.67 |
| fabian-asciiart | **1,160.54** | timeout | timeout | different | crash | timeout | different |
| fabian-awib | **2,004.88** | error | 17,785.00† | different | crash | timeout | different |
| fabian-bench-2 | **1,048.21** | 37,777.08† | 104,943.21† | 105,691.04† | 18,121.29† | 25,112.67† | 1,517.58 |
| fabian-busy-beaver | **3,092.08** | 45,625.08† | 45,492.96† | 46,365.42† | crash | 46,508.62† | 49,920.46† |
| fabian-cat-3 | **1,391.96** | error | 37,386.29† | different | crash | crash | 4,275.17 |
| fabian-cell-size-4 | **1,037.88** | different | timeout | 1,887.38 | 1,406.21 | 2,149.58 | different |
| fabian-cell-size-5 | **1,044.79** | 1,133.54 | timeout | 1,779.50 | 1,297.21 | 1,988.00 | 2,813.96 |
| fabian-hanoi-opt | **1,881.79** | different | 59,845.00† | 67,089.62† | 53,292.04† | 5,558.42 | different |
| fabian-hello | **996.08** | 1,031.62 | 1,022.12 | 1,686.12 | 1,189.38 | 1,863.25 | 1,584.83 |
| fabian-hello-short | **981.46** | 1,025.00 | 1,009.75 | 1,680.58 | 1,175.75 | 1,854.46 | 1,571.92 |
| fabian-order | **961.54** | error | timeout | different | crash | timeout | 146,652.17† |
| fabian-packbits | **955.21** | 1,000.00 | 984.92 | 1,650.58 | 1,153.00 | 1,816.33 | crash |
| fabian-password-vault | **967.46** | different | timeout | 1,808.33 | crash | different | different |
| fabian-power | **963.00** | 997.88 | 992.00 | 1,676.62 | 1,153.54 | 1,818.12 | 1,336.92 |
| fabian-prttab | **984.92** | 1,116.17 | 1,285.29 | 1,989.17 | different | 1,886.88 | different |
| fabian-quine-540 | **1,046.17** | 1,182.21 | 1,361.50 | 2,044.67 | 1,325.29 | 1,998.04 | 2,291.08 |
| fabian-squares | **1,055.88** | 1,148.33 | error | 2,257.42 | 1,557.58 | 2,262.17 | different |
| frerich-bottles-101 | **1,090.00** | 1,178.12 | 5,559.29 | 6,108.58 | 1,665.38 | 2,333.46 | different |
| frerich-hello | **976.38** | 1,012.33 | 1,003.58 | 1,682.54 | 1,158.33 | 1,830.83 | 1,434.42 |
| lukad-loops | **1,067.42** | 6,896.38 | 3,123.46 | 6,770.00 | 6,241.25 | 6,902.50 | 1,570.42 |
| lukad-mulrun | 1,135.75 | 7,197.88 | 214,051.54† | 512,053.25† | 515,456.71† | 521,534.79† | 1,657.08 |
| lukad-scan | **1,025.71** | 1,192.42 | 1,549.50 | 2,442.38 | 1,681.75 | 2,359.54 | 102,055.21† |
| lukad-writes | **2,405.79** | 3,415.54 | 390,448.92† | 380,924.71† | 13,900.12† | 11,479.21† | 13,895.96† |
| lukad-writes_nl | **2,414.62** | 3,353.50 | 382,712.58† | 383,225.46† | 387,032.42† | 389,539.88† | 386,821.33† |
| pablojorge-bizzfuzz | **1,032.50** | 1,097.96 | 1,226.33 | 1,917.33 | 1,296.92 | 1,971.96 | 4,750.79 |
| pablojorge-test | **953.96** | 992.21 | 983.62 | 1,653.29 | 1,143.58 | 1,809.75 | 1,307.33 |
| rdebath-Beer | **1,094.92** | different | timeout | 6,912.71 | 1,731.88 | 2,362.88 | different |
| rdebath-Bench | **994.08** | 1,906.83 | timeout | 215,381.04† | 2,009.12 | 2,667.12 | 1,374.75 |
| rdebath-BusyBeaver | **3,048.88** | 45,077.00† | 44,821.58† | 45,661.58† | crash | 46,015.96† | 49,416.54† |
| rdebath-Cellsize | **1,017.54** | 1,136.21 | timeout | 1,787.00 | 1,276.29 | 1,969.58 | 3,753.29 |
| rdebath-Cellsize2 | **1,015.42** | 1,166.50 | different | 1,834.75 | 1,322.42 | 2,001.08 | 4,049.75 |
| rdebath-Cellsize3 | **991.04** | different | different | 1,714.25 | 1,220.62 | 1,900.50 | 1,720.33 |
| rdebath-Cellsize4 | **1,000.29** | different | timeout | 1,886.08 | 1,371.83 | 2,086.04 | different |
| rdebath-Cellsize5 | **1,017.08** | 1,113.67 | timeout | 1,761.42 | 1,252.71 | 1,937.58 | 2,740.25 |
| rdebath-Endtest | **999.88** | different | different | different | crash | different | 2,130.21 |
| rdebath-Euler1 | **990.33** | 1,110.58 | different | 1,994.46 | 1,379.42 | 1,931.12 | timeout |
| rdebath-Euler1-orig | **983.75** | 1,053.54 | different | 1,864.21 | 1,327.08 | 1,856.25 | timeout |
| rdebath-Euler5 | **1,022.96** | 1,152.29 | timeout | 1,996.08 | 1,338.58 | 2,020.04 | timeout |
| rdebath-Euler5-orig | **1,040.08** | error | timeout | 1,879.12 | 1,322.17 | 1,976.96 | 2,279.71 |
| rdebath-Golden | **3,279.83** | timeout | 9,644.38 | 13,086.08† | 11,209.71† | 11,802.21† | timeout |
| rdebath-Hello | **965.58** | 1,016.21 | 997.58 | 1,676.96 | 1,160.38 | 1,827.00 | 1,461.17 |
| rdebath-Hello2 | **968.75** | 1,017.50 | 1,000.67 | 1,672.12 | 1,163.46 | 1,835.33 | 1,593.50 |
| rdebath-Kiloseconds | **963.96** | different | timeout | 1,711.12 | crash | different | different |
| rdebath-LostKng | **6,105.33** | timeout | timeout | timeout | crash | 36,440.08† | timeout |
| rdebath-OptimTease | **1,872.04** | crash | 3,763.62 | different | crash | crash | 1,390,562.25† |
| rdebath-PIdigits | **1,261.04** | 5,280.50 | timeout | timeout | 6,200.00 | 6,521.75 | different |
| rdebath-PIdigits-orig | **1,028.42** | 1,113.00 | 1,068.25 | 1,759.62 | 1,266.29 | 1,960.38 | 2,600.04 |
| rdebath-Precalc | **989.67** | different | different | 1,722.54 | 1,208.88 | 1,883.08 | different |
| rdebath-PrecalcBreak | **997.71** | 1,076.25 | different | 1,745.62 | 1,227.46 | 1,902.00 | different |
| rdebath-Prime2 | **1,039.21** | different | different | different | 1,515.62 | 2,061.96 | different |
| rdebath-Prttab | **971.58** | 1,077.04 | 1,264.71 | 1,960.12 | different | 1,870.42 | different |
| rdebath-Skiploop | **1,019.33** | 1,336.33 | 1,116.71 | 2,595.54 | timeout | 2,571.58 | 8,139,298.88† |
| rdebath-Sorry-needs-16 | **973.62** | 1,038.42 | 1,019.71 | 1,695.38 | 1,182.04 | 1,841.00 | 1,838.58 |
| rdebath-Sorry-needs-32 | **981.88** | 1,041.75 | 1,025.50 | 1,706.46 | 1,190.17 | 1,844.58 | 1,837.92 |
| rdebath-Tribit | **964.38** | 1,032.83 | different | 1,675.12 | 1,177.67 | 1,836.29 | different |
| rdebath-al-count-0 | **960.46** | 1,005.38 | 998.04 | 1,662.88 | 1,154.12 | 1,816.92 | 1,397.46 |
| rdebath-bitwidth | **1,046.12** | error | different | 1,868.17 | 1,341.92 | 2,031.25 | different |
| rdebath-cell-max | 1,033.50 | 1,090.71 | different | 1,748.29 | 1,244.75 | 1,927.71 | 2,339.12 |
| rdebath-cell-type | **984.17** | 1,057.83 | different | 1,703.38 | 1,195.21 | 1,863.71 | different |
| rdebath-cells100k | **1,137.79** | error | 2,970.46 | 4,332.38 | crash | 5,030.17 | 1,804.54 |
| rdebath-cells30k | **1,059.33** | 1,104.29 | 3,891.46 | 4,722.96 | crash | 1,912.46 | 1,642.08 |
| rdebath-chess | **995.96** | 1,210.58 | 2,050.00 | 2,757.17 | 1,301.67 | 1,971.50 | 39,020.50† |
| rdebath-cristofd-30000 | **1,109.46** | 1,139.50 | 3,280.00 | 5,918.67 | crash | 6,072.83 | 1,656.42 |
| rdebath-cristofd-endtest | **947.29** | different | different | different | crash | different | 1,354.04 |
| rdebath-cristofd-misctest | **957.42** | 1,001.21 | 989.83 | 1,662.38 | 1,147.67 | 1,811.75 | 1,364.08 |
| rdebath-div10 | **957.12** | 1,000.54 | 987.58 | 1,667.79 | 1,149.42 | 1,810.25 | 1,318.88 |
| rdebath-fibint | **1,255.42** | different | different | 14,413.12† | 9,570.71 | 2,355.38 | different |
| rdebath-hellbox-103 | **973.46** | 1,036.25 | 1,013.92 | 1,689.50 | 1,192.17 | 1,847.46 | 1,508.50 |
| rdebath-hello_ | **968.25** | 1,012.54 | 1,005.38 | 1,689.29 | 1,162.88 | 1,827.88 | 1,456.50 |
| rdebath-md5.gw | **952.75** | 1,012.50 | 992.42 | 1,671.50 | 1,161.00 | error | error |
| rdebath-md5.hw | **949.12** | 1,010.29 | 989.67 | 1,675.79 | 1,160.50 | error | error |
| rdebath-mul10 | **955.38** | 997.12 | 988.25 | 1,670.92 | 1,146.62 | 1,812.38 | 1,331.12 |
| rdebath-numwarp | **1,057.33** | error | 1,547.42 | different | 1,333.04 | 2,020.25 | 3,253.75 |
| rdebath-oobrain | **1,161.50** | error | timeout | 2,875.62 | 1,889.79 | 2,754.08 | 15,150.33† |
| rdebath-squaresums | **1,033.33** | 1,089.50 | different | 2,968.42 | 2,450.58 | 3,105.38 | different |
| rdebath-too-slow | **989.58** | 1,058.08 | 1,043.83 | 1,750.58 | 1,211.12 | 1,860.33 | 1,971.33 |
| rdebath-txtbf | **1,412.12** | timeout | error | different | crash | timeout | 6,785.62 |
| rdebath-utm | **1,423.46** | timeout | 2,608.79 | different | 2,955.83 | 3,571.00 | 3,645.17 |
| rdebath-varia | **948.17** | 1,003.92 | 984.88 | 1,664.04 | 1,154.29 | 1,802.79 | 1,296.17 |
| sange-196 | **1,047.46** | different | timeout | crash | 1,653.62 | 1,963.12 | different |
| sange-196-commented | **1,056.88** | different | timeout | crash | 1,667.83 | 1,969.58 | different |
| sange-2d_table | **973.12** | 1,039.33 | 1,008.21 | 1,708.88 | 1,190.38 | 1,859.50 | 2,035.25 |
| sange-666 | **952.83** | 998.58 | 992.29 | 1,675.79 | 1,150.42 | 1,810.50 | 1,359.00 |
| sange-99botles | **1,151.17** | different | timeout | 6,354.96 | 1,910.54 | 2,563.96 | different |
| sange-BFI | **1,255.62** | timeout | timeout | timeout | 29,513.04† | 2,776.54 | timeout |
| sange-HELLOUM | **949.46** | 995.29 | 986.17 | 1,663.79 | 1,145.12 | 1,807.12 | 1,417.54 |
| sange-PI16 | **1,222.54** | different | timeout | 30,105.33† | 28,238.04† | 10,713.21† | different |
| sange-QUINEBF1 | **1,019.42** | 1,073.92 | timeout | 2,143.75 | 1,325.92 | 1,879.08 | 4,554.54 |
| sange-QUINEBF2 | **1,075.12** | error | 2,255.04 | 2,940.00 | 1,338.25 | 1,985.29 | 9,245.88 |
| sange-QUINEBF3 | **1,012.21** | 1,088.62 | 4,318.38 | 4,827.71 | 1,400.38 | 1,971.54 | 123,349.33† |
| sange-beer | **1,071.42** | different | timeout | 6,555.38 | 1,694.38 | 2,329.62 | different |
| sange-bockbeer | **1,081.33** | error | 5,438.83 | 5,825.12 | 1,740.08 | 2,398.04 | different |
| sange-cat | **1,311.42** | error | 37,345.42† | different | crash | crash | 4,215.67 |
| sange-cat2 | **1,258.58** | timeout | timeout | different | crash | timeout | different |
| sange-char | **938.21** | 986.04 | timeout | 1,726.58 | different | 1,783.75 | different |
| sange-css-brainfuck | **1,006.88** | different | 1,842.29 | 2,744.04 | crash | different | different |
| sange-fibo7 | **960.33** | 1,014.00 | 1,002.08 | 1,676.46 | different | 1,825.25 | different |
| sange-gameoflife | **7,324.83** | different | timeout | timeout | 3,226,108.25† | 3,250,314.54† | 33,036.54† |
| sange-hanoi | **1,823.96** | different | 1,972,587.29† | 2,771,003.96† | 84,984.12† | 41,077.67† | timeout |
| sange-hello2 | **954.83** | 1,005.67 | 993.96 | 1,670.08 | 1,157.50 | 1,816.42 | 1,439.54 |
| sange-hello3 | **950.00** | 1,006.29 | 989.88 | 1,657.75 | 1,156.50 | 1,815.08 | 1,429.42 |
| sange-hello_world | **958.96** | 1,007.12 | 996.71 | 1,675.38 | 1,162.08 | 1,827.00 | 1,433.92 |
| sange-hellom | **955.83** | 1,003.71 | 991.75 | 1,663.92 | 1,158.25 | 1,818.50 | 1,423.04 |
| sange-jb-quine | **1,198.12** | 1,950.04 | 3,264.29 | 3,933.88 | 2,125.83 | 2,772.25 | different |
| sange-mul | **949.21** | 991.88 | 986.54 | 1,653.71 | 1,142.08 | 1,806.17 | 1,344.42 |
| sange-numwarp | **1,026.92** | error | 1,155.42 | different | 1,257.29 | 1,951.62 | 3,374.25 |
| sange-oobrain | **1,150.54** | error | timeout | 2,843.04 | 1,887.17 | 2,754.42 | 15,512.58† |
| sange-quine-bock | **1,667.17** | 4,851.58 | 6,663.46 | 7,469.25 | 5,479.96 | 6,209.21 | 14,805.42† |
| sange-quine410 | **1,026.62** | 1,142.42 | 1,279.58 | 1,963.29 | 1,289.58 | 1,956.75 | 2,077.62 |
| sange-quine414 | **1,021.71** | 1,141.21 | 1,278.50 | 1,947.79 | 1,291.96 | 1,965.29 | 2,084.21 |
| sange-quine505 | **1,022.50** | 1,113.79 | 1,277.83 | 1,966.92 | 1,268.33 | 1,934.38 | 2,136.29 |
| sange-quinebf | **1,007.50** | different | timeout | 2,092.08 | 1,371.50 | 2,041.62 | 74,371.58† |
| sange-rev | **1,358.50** | error | 37,182.75† | different | crash | crash | 4,254.17 |
| sange-ryan-beer | **1,074.58** | 1,162.25 | 5,540.54 | 5,848.38 | 1,616.83 | 2,292.42 | crash |
| sange-ryanquine | **1,161.21** | error | 2,645.67 | 3,421.38 | 2,230.54 | 2,928.88 | 5,785.54 |
| sange-selfportrait | **3,032.08** | 10,998.75† | timeout | 16,188.42† | crash | 11,983.33† | 22,311.25† |
| sange-triangle | **1,010.58** | 1,052.46 | 1,677.04 | 2,391.04 | 1,238.38 | 1,892.88 | 1,775.67 |
| sange-varia | **955.92** | 1,017.00 | 999.04 | 1,671.67 | 1,163.42 | 1,814.62 | 1,306.25 |
| sange-yapi | **1,119.08** | 1,517.58 | different | 2,346.46 | 1,745.25 | 2,402.54 | 2,807.04 |

</details>

<details>
<summary>rbfj through hpbf-O1 (µs)</summary>

| Program | turbofuck | rbfj | rodrigodd | bf-jit-rs | rustfuck | brainfly | hpbf-O1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3c1u-bench | **1,014.04** | 175,228.04† | 40,888.38† | 28,954.29† | different | 359,110.79† | 17,829.46† |
| cristofani-392quine | **1,075.46** | 2,218.79 | 2,747.21 | 1,404.04 | 2,553.79 | 39,104.04† | 16,407.21† |
| cristofani-400quine | **1,069.17** | 2,229.50 | 2,791.58 | 1,412.21 | 2,563.29 | 39,627.08† | 16,534.17† |
| cristofani-chessboard | **1,185.71** | 3,936.62 | 9,402.79 | 1,419.08 | different | 44,219.00† | 82,027.33† |
| cristofani-dquine | **1,113.71** | 3,260.83 | 4,174.67 | 1,450.42 | 2,707.88 | 42,299.46† | 19,104.00† |
| cristofani-head | **1,028.75** | 1,577.00 | 1,797.17 | 1,384.54 | different | 33,480.21† | 13,313.71† |
| cristofani-jabh | **1,006.42** | 1,754.04 | 2,208.71 | 1,210.08 | 2,412.50 | 33,728.29† | 16,686.25† |
| cristofani-life | **1,389.96** | 4,008.29 | 8,098.38 | 1,834.50 | crash | 53,463.21† | 48,912.42† |
| cristofani-sierpinski | **1,047.92** | 1,809.62 | 2,517.12 | 1,243.17 | 2,457.33 | 35,458.92† | 15,531.17† |
| cristofani-squares | **1,081.17** | 2,101.75 | 2,581.71 | 1,420.50 | 2,610.75 | 40,470.58† | 15,573.62† |
| cristofani-tictactoe | **2,593.25** | 7,647.04 | 9,675.29 | 5,692.00 | crash | 169,287.50† | 55,011.08† |
| cristofani-xmastree | **1,046.42** | crash | 3,435.25 | error | different | 35,439.62† | 16,121.83† |
| fabian-abc | **1,018.12** | 2,225.25 | 2,856.92 | 1,231.88 | crash | 34,512.62† | 20,674.75† |
| fabian-asciiart | **1,160.54** | crash | 17,311.67† | error | different | different | 21,534.00† |
| fabian-awib | **2,004.88** | crash | 392,860.17† | error | different | different | 944,679.79† |
| fabian-bench-2 | **1,048.21** | 163,374.83† | 37,244.75† | 28,088.58† | 23,360.17† | 353,337.96† | 17,651.67† |
| fabian-busy-beaver | **3,092.08** | 48,226.04† | 71,818.08† | 89,476.08† | 47,098.17† | 187,410.79† | 69,154.62† |
| fabian-cat-3 | **1,391.96** | crash | 37,502.75† | crash | different | timeout | 16,461.17† |
| fabian-cell-size-4 | **1,037.88** | 12,992.42† | 18,935.83† | 1,295.33 | 2,539.67 | 43,010.42† | 26,363.71† |
| fabian-cell-size-5 | **1,044.79** | 3,959.92 | 5,496.21 | 1,252.42 | 2,460.67 | 37,780.46† | 16,276.21† |
| fabian-hanoi-opt | **1,881.79** | 129,318.96† | 95,451.58† | 50,233.17† | 5,707.33 | 429,279.58† | 131,017.38† |
| fabian-hello | **996.08** | 1,576.67 | 1,765.88 | 1,203.42 | 2,356.21 | 32,711.38† | 13,788.46† |
| fabian-hello-short | **981.46** | 1,562.25 | 1,745.92 | 1,188.00 | 2,288.46 | 32,932.50† | 14,025.38† |
| fabian-order | **961.54** | crash | 29,932.08† | error | different | 47,111.46† | 79,249.71† |
| fabian-packbits | **955.21** | 1,384.58 | 1,492.62 | 1,163.12 | 2,183.58 | 31,456.75† | 12,456.12† |
| fabian-password-vault | **967.46** | crash | 51,982.79† | error | different | different | 900,281.96† |
| fabian-power | **963.00** | 1,351.54 | 1,440.50 | 1,167.54 | 2,205.62 | 31,358.29† | 11,366.92† |
| fabian-prttab | **984.92** | different | 42,485.21† | 1,231.25 | 2,238.46 | 55,054.71† | 59,069.71† |
| fabian-quine-540 | **1,046.17** | 2,524.75 | 3,462.42 | 1,431.88 | 2,422.21 | 41,381.08† | 16,118.21† |
| fabian-squares | **1,055.88** | 2,226.29 | 2,715.00 | 1,499.88 | 2,498.71 | 44,496.67† | 15,276.83† |
| frerich-bottles-101 | **1,090.00** | 7,122.46 | 24,769.46† | 1,320.42 | different | 56,507.67† | 54,173.67† |
| frerich-hello | **976.38** | 1,551.88 | 1,641.12 | 1,176.88 | 2,223.33 | 31,847.54† | 12,297.79† |
| lukad-loops | **1,067.42** | 18,529.42† | 7,836.71 | 6,240.33 | 7,371.50 | 154,693.71† | 12,856.12† |
| lukad-mulrun | 1,135.75 | 1,516,366.75† | 528,845.29† | 520,605.08† | 513,621.42† | 746,475.42† | 16,525.04† |
| lukad-scan | **1,025.71** | 14,232.92† | 32,548.62† | 2,094.71 | 2,820.42 | 166,306.58† | 171,626.75† |
| lukad-writes | **2,405.79** | 15,780.46† | 385,079.29† | 4,231.83 | crash | 488,512.79† | 23,159.54† |
| lukad-writes_nl | **2,414.62** | 387,005.00† | 384,715.25† | 4,207.46 | crash | 462,948.54† | 399,001.71† |
| pablojorge-bizzfuzz | **1,032.50** | 2,864.12 | 3,674.83 | 1,232.50 | 2,336.33 | 37,027.12† | 31,202.21† |
| pablojorge-test | **953.96** | 1,294.88 | 1,319.96 | 1,151.62 | 2,170.21 | 31,254.29† | 11,407.54† |
| rdebath-Beer | **1,094.92** | 6,386.75 | 12,332.12† | 1,385.33 | 2,404.54 | 57,456.25† | 23,002.92† |
| rdebath-Bench | **994.08** | 215,380.42† | 2,433.71 | 2,011.50 | 3,015.67 | 416,968.33† | 12,983.79† |
| rdebath-BusyBeaver | **3,048.88** | 48,458.88† | 78,999.83† | 88,301.42† | 46,426.92† | 183,826.50† | 66,344.29† |
| rdebath-Cellsize | **1,017.54** | 4,684.75 | 6,948.96 | 1,239.71 | 2,359.54 | 37,771.75† | 17,474.58† |
| rdebath-Cellsize2 | **1,015.42** | 12,160.12† | 11,148.12† | 1,239.54 | 2,318.08 | 37,829.17† | 15,976.62† |
| rdebath-Cellsize3 | **991.04** | 3,817.29 | 3,801.33 | 1,203.17 | 2,266.29 | 33,513.29† | 12,262.25† |
| rdebath-Cellsize4 | **1,000.29** | 12,938.42† | 18,632.04† | 1,246.17 | 2,312.92 | 41,680.54† | 25,451.54† |
| rdebath-Cellsize5 | **1,017.08** | 3,842.58 | 5,319.62 | 1,221.71 | 2,317.62 | 37,434.12† | 15,852.33† |
| rdebath-Endtest | **999.88** | crash | 3,701.08 | error | different | different | 19,909.88† |
| rdebath-Euler1 | **990.33** | 5,255.79 | 17,030.08† | 1,339.96 | 2,332.21 | 48,835.08† | 28,245.17† |
| rdebath-Euler1-orig | **983.75** | 2,311.17 | 2,726.83 | 1,320.46 | 2,279.00 | 36,638.33† | 13,318.17† |
| rdebath-Euler5 | **1,022.96** | 5,248.25 | 19,020.42† | 1,298.54 | 2,336.96 | 48,905.92† | 32,177.38† |
| rdebath-Euler5-orig | **1,040.08** | 2,630.42 | 3,613.96 | 1,292.92 | 2,366.33 | 36,356.38† | 18,613.08† |
| rdebath-Golden | **3,279.83** | 22,939.08† | 25,555.42† | 14,049.88† | 12,277.42† | 247,819.83† | 104,603.00† |
| rdebath-Hello | **965.58** | 1,614.67 | 1,815.71 | 1,166.71 | 2,203.33 | 32,098.46† | 14,028.50† |
| rdebath-Hello2 | **968.75** | 1,547.25 | 1,781.67 | 1,177.83 | 2,221.58 | 32,140.33† | 14,592.88† |
| rdebath-Kiloseconds | **963.96** | crash | 11,128.58† | error | different | different | 217,261.67† |
| rdebath-LostKng | **6,105.33** | crash | timeout | crash | error | timeout | 3,147,434.42† |
| rdebath-OptimTease | **1,872.04** | crash | timeout | crash | different | 751,068.88† | timeout |
| rdebath-PIdigits | **1,261.04** | 12,898.04† | 13,143.83† | 6,795.08 | timeout | 186,759.54† | 28,079.83† |
| rdebath-PIdigits-orig | **1,028.42** | 2,532.50 | 3,511.79 | 1,245.54 | 2,355.12 | 35,830.29† | 24,713.42† |
| rdebath-Precalc | **989.67** | 3,160.25 | 4,448.71 | 1,204.46 | 2,249.21 | 34,264.96† | 12,631.46† |
| rdebath-PrecalcBreak | **997.71** | 3,086.38 | 4,387.83 | 1,208.62 | 2,256.58 | 35,189.50† | 15,235.21† |
| rdebath-Prime2 | **1,039.21** | 7,887.88 | 12,100.50† | 1,429.92 | different | 51,011.96† | 26,729.21† |
| rdebath-Prttab | **971.58** | different | 15,316.71† | 1,200.71 | 2,180.33 | 44,536.38† | 30,745.33† |
| rdebath-Skiploop | **1,019.33** | 64,183.04† | 3,009.75 | 1,242.79 | 2,358.17 | 39,583.83† | 16,626.62† |
| rdebath-Sorry-needs-16 | **973.62** | 2,435.62 | 2,910.33 | 1,179.88 | 2,223.21 | 33,935.83† | 13,531.88† |
| rdebath-Sorry-needs-32 | **981.88** | 2,426.88 | 2,905.62 | 1,184.96 | 2,228.46 | 34,221.71† | 13,473.50† |
| rdebath-Tribit | **964.38** | 1,941.67 | 2,253.33 | 1,175.50 | 2,191.71 | 32,098.38† | 12,493.04† |
| rdebath-al-count-0 | **960.46** | 1,376.29 | 1,475.38 | 1,159.83 | 2,195.54 | 31,022.79† | 11,935.54† |
| rdebath-bitwidth | **1,046.12** | 7,626.29 | 10,464.62† | 1,252.42 | 2,339.88 | 41,759.54† | 36,368.75† |
| rdebath-cell-max | 1,033.50 | 2,611.42 | 3,450.25 | 1,225.17 | 2,318.96 | 35,338.96† | 18,169.29† |
| rdebath-cell-type | **984.17** | 2,375.96 | 2,783.08 | 1,192.25 | 2,224.29 | 33,344.79† | 12,110.29† |
| rdebath-cells100k | **1,137.79** | crash | timeout | crash | crash | timeout | 13,796.50† |
| rdebath-cells30k | **1,059.33** | 4,984.00 | 1,869.29 | 4,381.04 | 2,359.67 | 94,760.58† | 13,419.71† |
| rdebath-chess | **995.96** | 11,248.54† | 452,798.08† | 1,332.96 | 2,311.33 | 93,275.12† | 222,113.29† |
| rdebath-cristofd-30000 | **1,109.46** | 5,882.96 | 5,874.33 | 5,445.50 | 6,529.04 | 107,724.75† | 13,307.46† |
| rdebath-cristofd-endtest | **947.29** | crash | 1,498.83 | error | different | different | 11,882.92† |
| rdebath-cristofd-misctest | **957.42** | 1,446.71 | 1,592.54 | 1,158.79 | 2,188.38 | 31,505.75† | 11,932.42† |
| rdebath-div10 | **957.12** | 1,446.25 | 1,560.62 | 1,153.79 | 2,180.46 | 30,652.21† | 10,837.17† |
| rdebath-fibint | **1,255.42** | 37,643.79† | 19,609.08† | 9,669.58 | 6,410.21 | 295,484.83† | 58,136.21† |
| rdebath-hellbox-103 | **973.46** | 2,093.08 | 2,799.29 | 1,185.58 | 2,229.75 | 33,133.88† | 15,257.17† |
| rdebath-hello_ | **968.25** | 1,710.42 | 1,841.50 | 1,178.67 | 2,219.62 | 31,955.29† | 11,960.88† |
| rdebath-md5.gw | **952.75** | crash | 2,184.33 | 1,160.62 | error | 32,491.92† | error |
| rdebath-md5.hw | **949.12** | crash | 2,186.12 | 1,159.21 | error | 31,785.62† | error |
| rdebath-mul10 | **955.38** | 1,381.21 | 1,492.29 | 1,159.04 | 2,192.00 | 30,974.08† | 11,197.25† |
| rdebath-numwarp | **1,057.33** | 2,720.38 | 5,158.67 | 1,252.62 | different | 38,898.04† | 63,502.62† |
| rdebath-oobrain | **1,161.50** | 29,013.83† | 54,348.17† | 1,419.96 | 2,550.71 | 117,635.33† | 186,101.75† |
| rdebath-squaresums | **1,033.33** | 3,423.00 | 4,114.58 | 2,433.79 | 3,519.46 | 61,667.67† | 16,141.08† |
| rdebath-too-slow | **989.58** | 2,632.42 | 3,777.67 | 1,199.29 | 2,271.50 | 34,823.33† | 13,768.08† |
| rdebath-txtbf | **1,412.12** | crash | 112,985.75† | error | different | 185,617.58† | 19,100.04† |
| rdebath-utm | **1,423.46** | 8,293.75 | 46,380.33† | 3,773.58 | different | 150,797.12† | 29,326.00† |
| rdebath-varia | **948.17** | 1,529.75 | 1,784.58 | 1,162.46 | 2,171.75 | 30,841.96† | 11,002.71† |
| sange-196 | **1,047.46** | 4,309.29 | 5,719.96 | 1,570.96 | timeout | 46,279.67† | 28,754.83† |
| sange-196-commented | **1,056.88** | 4,320.04 | 5,774.71 | 1,568.62 | crash | 45,784.38† | 28,960.67† |
| sange-2d_table | **973.12** | 1,877.12 | 2,314.50 | 1,180.04 | 2,237.04 | 33,154.75† | 19,899.29† |
| sange-666 | **952.83** | 1,368.71 | 1,420.79 | 1,164.21 | 2,182.88 | 31,187.58† | 11,583.21† |
| sange-99botles | **1,151.17** | 7,966.12 | 18,316.75† | 1,556.00 | 2,630.17 | 60,069.83† | 21,529.71† |
| sange-BFI | **1,255.62** | 53,576.29† | 27,329.75† | 30,222.42† | timeout | 300,818.04† | 79,410.29† |
| sange-HELLOUM | **949.46** | 1,521.62 | 1,609.29 | 1,159.08 | 2,177.42 | 31,445.62† | 11,949.08† |
| sange-PI16 | **1,222.54** | 65,030.92† | 38,021.12† | 28,177.17† | 19,891.54† | 372,939.08† | 31,366.42† |
| sange-QUINEBF1 | **1,019.42** | 2,826.83 | 3,384.08 | 1,312.58 | 2,287.17 | 37,582.92† | 18,071.88† |
| sange-QUINEBF2 | **1,075.12** | 6,849.79 | 6,764.92 | 1,272.83 | 2,419.75 | 45,920.21† | 41,329.29† |
| sange-QUINEBF3 | **1,012.21** | 18,941.67† | 6,060.71 | 1,237.50 | 2,248.92 | 41,858.25† | 18,147.96† |
| sange-beer | **1,071.42** | 6,220.04 | 11,801.12† | 1,352.42 | 2,348.00 | 55,842.08† | 22,351.62† |
| sange-bockbeer | **1,081.33** | 7,786.38 | 18,395.42† | 1,328.79 | 2,421.12 | 55,032.83† | 55,960.04† |
| sange-cat | **1,311.42** | crash | different | crash | different | crash | 16,940.21† |
| sange-cat2 | **1,258.58** | crash | 37,726.96† | error | crash | timeout | 15,873.46† |
| sange-char | **938.21** | different | 1,441.42 | 1,142.67 | different | 31,342.79† | 12,097.46† |
| sange-css-brainfuck | **1,006.88** | crash | 16,761.75† | error | different | different | 54,149.54† |
| sange-fibo7 | **960.33** | different | 1,828.38 | 1,171.54 | 2,156.12 | 31,960.50† | 12,218.33† |
| sange-gameoflife | **7,324.83** | 3,664,988.42† | 3,133,811.29† | 3,329,373.04† | crash | 3,818,138.17† | 50,252.00† |
| sange-hanoi | **1,823.96** | 3,939,594.17† | 185,111.12† | 86,993.29† | 39,802.67† | 4,273,851.62† | 113,107.25† |
| sange-hello2 | **954.83** | 1,690.50 | 1,781.21 | 1,170.62 | 2,193.67 | 31,907.67† | 11,885.38† |
| sange-hello3 | **950.00** | 1,629.88 | 1,723.38 | 1,164.38 | 2,185.54 | 31,871.75† | 11,984.21† |
| sange-hello_world | **958.96** | 1,610.04 | 1,768.38 | 1,170.42 | 2,208.79 | 31,736.42† | 11,966.29† |
| sange-hellom | **955.83** | 1,532.17 | 1,616.75 | 1,169.08 | 2,195.08 | 31,474.46† | 11,939.21† |
| sange-jb-quine | **1,198.12** | 8,130.25 | 10,351.29† | 2,626.83 | 3,163.58 | 83,583.50† | 39,529.58† |
| sange-mul | **949.21** | 1,376.96 | 1,440.25 | 1,158.04 | 2,176.33 | 30,967.67† | 11,049.67† |
| sange-numwarp | **1,026.92** | 2,745.12 | 4,393.88 | 1,224.38 | different | 38,038.42† | 30,419.33† |
| sange-oobrain | **1,150.54** | 29,156.96† | 55,670.71† | 1,421.00 | 2,540.12 | 119,133.21† | 187,465.42† |
| sange-quine-bock | **1,667.17** | 14,260.33† | 19,107.58† | 8,480.54 | 6,371.00 | 188,948.21† | 39,120.83† |
| sange-quine410 | **1,026.62** | 2,156.54 | 2,689.96 | 1,384.00 | 2,355.17 | 38,308.04† | 15,776.62† |
| sange-quine414 | **1,021.71** | 2,167.46 | 2,705.62 | 1,381.67 | 2,366.54 | 38,559.04† | 15,785.50† |
| sange-quine505 | **1,022.50** | 2,333.04 | 3,039.75 | 1,308.21 | 2,355.25 | 37,579.67† | 17,678.75† |
| sange-quinebf | **1,007.50** | 2,637.88 | 3,249.96 | 1,369.62 | 2,386.58 | 39,369.50† | 17,709.62† |
| sange-rev | **1,358.50** | crash | timeout | crash | different | different | 16,375.42† |
| sange-ryan-beer | **1,074.58** | 3,294.12 | 8,921.83 | 1,285.83 | 2,353.46 | 43,989.50† | 38,080.12† |
| sange-ryanquine | **1,161.21** | 5,607.96 | 7,555.58 | 2,399.54 | 3,225.29 | 95,091.75† | 30,539.00† |
| sange-selfportrait | **3,032.08** | 22,419.00† | 31,349.12† | 19,770.42† | 12,192.29† | 357,949.08† | 74,505.67† |
| sange-triangle | **1,010.58** | 1,864.42 | 2,685.50 | 1,243.96 | 2,262.12 | 35,550.42† | 14,413.33† |
| sange-varia | **955.92** | 1,661.21 | 2,109.00 | 1,166.92 | 2,196.62 | 30,684.12† | 11,280.42† |
| sange-yapi | **1,119.08** | 3,379.00 | 4,252.96 | 1,780.92 | 2,801.83 | 50,255.12† | 24,829.54† |

</details>

<details>
<summary>hpbf-O5 through cranefack-O3 (µs)</summary>

| Program | turbofuck | hpbf-O5 | cranefack-O3 |
| --- | ---: | ---: | ---: |
| 3c1u-bench | **1,014.04** | 19,898.50† | different |
| cristofani-392quine | **1,075.46** | 21,328.42† | 2,240.46 |
| cristofani-400quine | **1,069.17** | 21,954.58† | 2,208.50 |
| cristofani-chessboard | **1,185.71** | 189,895.92† | 4,793.17 |
| cristofani-dquine | **1,113.71** | 31,769.96† | 9,681.67 |
| cristofani-head | **1,028.75** | 15,058.54† | 1,603.75 |
| cristofani-jabh | **1,006.42** | 21,994.88† | 2,249.12 |
| cristofani-life | **1,389.96** | 103,394.67† | 11,949.00† |
| cristofani-sierpinski | **1,047.92** | 19,845.71† | 2,291.04 |
| cristofani-squares | **1,081.17** | 19,283.92† | 1,923.88 |
| cristofani-tictactoe | **2,593.25** | 101,521.08† | 6,832.38 |
| cristofani-xmastree | **1,046.42** | 21,213.62† | 1,864.12 |
| fabian-abc | **1,018.12** | 30,434.12† | 2,161.83 |
| fabian-asciiart | **1,160.54** | 25,099.00† | 8,659.96 |
| fabian-awib | **2,004.88** | 2,346,633.08† | different |
| fabian-bench-2 | **1,048.21** | 19,166.96† | 1,773.42 |
| fabian-busy-beaver | **3,092.08** | 70,633.17† | 49,243.58† |
| fabian-cat-3 | **1,391.96** | 17,259.88† | 4,292.67 |
| fabian-cell-size-4 | **1,037.88** | 15,253.04† | 4,615.75 |
| fabian-cell-size-5 | **1,044.79** | 20,262.75† | 2,837.92 |
| fabian-hanoi-opt | **1,881.79** | 283,277.71† | different |
| fabian-hello | **996.08** | 16,146.33† | 1,585.46 |
| fabian-hello-short | **981.46** | 16,061.46† | 1,574.38 |
| fabian-order | **961.54** | 92,700.67† | 146,409.75† |
| fabian-packbits | **955.21** | 13,911.33† | crash |
| fabian-password-vault | **967.46** | 654,786.71† | different |
| fabian-power | **963.00** | 11,491.79† | 1,348.83 |
| fabian-prttab | **984.92** | 77,982.00† | different |
| fabian-quine-540 | **1,046.17** | 22,229.29† | 2,758.12 |
| fabian-squares | **1,055.88** | 18,837.08† | 1,940.92 |
| frerich-bottles-101 | **1,090.00** | 74,139.62† | different |
| frerich-hello | **976.38** | 12,785.00† | 1,438.04 |
| lukad-loops | **1,067.42** | 13,091.42† | 1,580.04 |
| lukad-mulrun | 1,135.75 | 17,403.96† | 1,692.54 |
| lukad-scan | **1,025.71** | 33,347.08† | 102,318.96† |
| lukad-writes | **2,405.79** | 26,169.92† | 15,834.88† |
| lukad-writes_nl | **2,414.62** | 407,662.25† | 386,273.12† |
| pablojorge-bizzfuzz | **1,032.50** | 60,653.25† | 4,772.88 |
| pablojorge-test | **953.96** | 11,504.17† | 1,303.00 |
| rdebath-Beer | **1,094.92** | 25,294.58† | different |
| rdebath-Bench | **994.08** | 13,638.58† | 1,389.75 |
| rdebath-BusyBeaver | **3,048.88** | 71,315.67† | 48,908.04† |
| rdebath-Cellsize | **1,017.54** | 20,033.92† | 4,028.96 |
| rdebath-Cellsize2 | **1,015.42** | 14,403.79† | 3,440.71 |
| rdebath-Cellsize3 | **991.04** | 12,666.96† | 1,743.08 |
| rdebath-Cellsize4 | **1,000.29** | 14,670.33† | 4,500.25 |
| rdebath-Cellsize5 | **1,017.08** | 19,936.25† | 2,765.17 |
| rdebath-Endtest | **999.88** | 23,586.79† | 2,139.08 |
| rdebath-Euler1 | **990.33** | 39,634.21† | timeout |
| rdebath-Euler1-orig | **983.75** | 14,457.25† | timeout |
| rdebath-Euler5 | **1,022.96** | 47,852.46† | timeout |
| rdebath-Euler5-orig | **1,040.08** | 27,668.04† | 2,489.96 |
| rdebath-Golden | **3,279.83** | 238,466.00† | timeout |
| rdebath-Hello | **965.58** | 16,975.58† | 1,470.50 |
| rdebath-Hello2 | **968.75** | 17,691.29† | 1,721.46 |
| rdebath-Kiloseconds | **963.96** | 167,967.38† | different |
| rdebath-LostKng | **6,105.33** | 4,270,229.79† | timeout |
| rdebath-OptimTease | **1,872.04** | timeout | 1,394,593.75† |
| rdebath-PIdigits | **1,261.04** | 43,609.00† | 5,344.58 |
| rdebath-PIdigits-orig | **1,028.42** | 38,649.62† | 8,510.08 |
| rdebath-Precalc | **989.67** | 13,505.33† | 1,846.00 |
| rdebath-PrecalcBreak | **997.71** | 14,512.17† | 2,110.04 |
| rdebath-Prime2 | **1,039.21** | 50,063.42† | different |
| rdebath-Prttab | **971.58** | 56,440.54† | different |
| rdebath-Skiploop | **1,019.33** | 22,060.50† | 8,144,440.12† |
| rdebath-Sorry-needs-16 | **973.62** | 14,627.62† | 1,979.92 |
| rdebath-Sorry-needs-32 | **981.88** | 14,691.58† | 1,978.88 |
| rdebath-Tribit | **964.38** | 13,961.00† | 1,568.83 |
| rdebath-al-count-0 | **960.46** | 13,978.83† | 1,459.12 |
| rdebath-bitwidth | **1,046.12** | 58,551.75† | different |
| rdebath-cell-max | 1,033.50 | 26,637.42† | 2,334.83 |
| rdebath-cell-type | **984.17** | 12,642.67† | 1,664.42 |
| rdebath-cells100k | **1,137.79** | 16,417.54† | 8,536.00 |
| rdebath-cells30k | **1,059.33** | 16,593.46† | 6,162.00 |
| rdebath-chess | **995.96** | 241,106.17† | 38,881.17† |
| rdebath-cristofd-30000 | **1,109.46** | 16,049.75† | 2,666.54 |
| rdebath-cristofd-endtest | **947.29** | 12,068.96† | 1,363.83 |
| rdebath-cristofd-misctest | **957.42** | 13,849.96† | 1,368.00 |
| rdebath-div10 | **957.12** | 11,074.29† | 1,320.08 |
| rdebath-fibint | **1,255.42** | 141,961.67† | 300,754.54† |
| rdebath-hellbox-103 | **973.46** | 19,125.25† | 1,512.04 |
| rdebath-hello_ | **968.25** | 12,207.50† | 1,453.08 |
| rdebath-md5.gw | **952.75** | error | error |
| rdebath-md5.hw | **949.12** | error | error |
| rdebath-mul10 | **955.38** | 11,294.71† | 1,334.12 |
| rdebath-numwarp | **1,057.33** | 146,627.67† | 3,394.38 |
| rdebath-oobrain | **1,161.50** | 346,514.54† | 15,599.42† |
| rdebath-squaresums | **1,033.33** | 23,168.29† | 2,460.00 |
| rdebath-too-slow | **989.58** | 15,084.50† | 2,133.08 |
| rdebath-txtbf | **1,412.12** | 19,579.58† | 6,791.75 |
| rdebath-utm | **1,423.46** | 42,293.62† | 3,650.67 |
| rdebath-varia | **948.17** | 11,203.79† | 1,296.58 |
| sange-196 | **1,047.46** | 47,472.96† | different |
| sange-196-commented | **1,056.88** | 47,335.46† | different |
| sange-2d_table | **973.12** | 36,809.92† | 2,037.29 |
| sange-666 | **952.83** | 11,915.38† | 1,364.25 |
| sange-99botles | **1,151.17** | 29,974.83† | 6,047.92 |
| sange-BFI | **1,255.62** | 105,064.17† | timeout |
| sange-HELLOUM | **949.46** | 12,288.38† | 1,414.29 |
| sange-PI16 | **1,222.54** | 48,594.33† | 66,420.33† |
| sange-QUINEBF1 | **1,019.42** | 28,474.00† | 7,456.58 |
| sange-QUINEBF2 | **1,075.12** | 71,774.67† | 9,261.00 |
| sange-QUINEBF3 | **1,012.21** | 27,950.62† | 123,103.67† |
| sange-beer | **1,071.42** | 24,829.62† | different |
| sange-bockbeer | **1,081.33** | 113,901.17† | crash |
| sange-cat | **1,311.42** | 18,325.54† | 4,198.71 |
| sange-cat2 | **1,258.58** | 15,837.67† | different |
| sange-char | **938.21** | 12,683.54† | different |
| sange-css-brainfuck | **1,006.88** | 110,674.42† | different |
| sange-fibo7 | **960.33** | 13,593.04† | different |
| sange-gameoflife | **7,324.83** | 65,811.29† | 33,165.42† |
| sange-hanoi | **1,823.96** | 220,518.12† | timeout |
| sange-hello2 | **954.83** | 12,397.50† | 1,443.08 |
| sange-hello3 | **950.00** | 12,668.54† | 1,430.42 |
| sange-hello_world | **958.96** | 12,392.12† | 1,440.00 |
| sange-hellom | **955.83** | 12,464.92† | 1,424.62 |
| sange-jb-quine | **1,198.12** | 92,024.33† | 16,012.67† |
| sange-mul | **949.21** | 11,108.83† | 1,355.38 |
| sange-numwarp | **1,026.92** | 47,448.67† | 3,563.67 |
| sange-oobrain | **1,150.54** | 367,942.54† | 15,810.83† |
| sange-quine-bock | **1,667.17** | 83,372.17† | 14,795.71† |
| sange-quine410 | **1,026.62** | 21,237.79† | 2,172.29 |
| sange-quine414 | **1,021.71** | 21,198.88† | 2,181.83 |
| sange-quine505 | **1,022.50** | 25,597.83† | 7,279.79 |
| sange-quinebf | **1,007.50** | 27,307.54† | 444,136.71† |
| sange-rev | **1,358.50** | 17,699.50† | 4,260.50 |
| sange-ryan-beer | **1,074.58** | 72,200.12† | 13,041.08† |
| sange-ryanquine | **1,161.21** | 60,782.71† | 20,676.21† |
| sange-selfportrait | **3,032.08** | 162,158.08† | 21,369.54† |
| sange-triangle | **1,010.58** | 18,228.96† | 1,838.88 |
| sange-varia | **955.92** | 11,210.75† | 1,306.12 |
| sange-yapi | **1,119.08** | 39,097.46† | 8,827.08 |

</details>

### Repeat of close or slower programs

2027-01-01 · one warm-up and 1,001 timed runs · [Raw nanoseconds](recheck-jit.csv) · [How to repeat](README.md#repeat-close-comparisons)

This separate check used only the nearest competitors from the full run. turbofuck had the lowest median on **22 of 22** programs. The gap was within 2% on 1 program. The full results above keep their original samples.

| Program | turbofuck (µs) | Fastest rival | Rival (µs) | Result |
| --- | ---: | --- | ---: | --- |
| cristofani-chessboard | 1,005.38 | easyaspi | 1,064.92 | Ahead |
| cristofani-head | 935.42 | easyaspi | 958.62 | Ahead |
| cristofani-jabh | 920.00 | easyaspi | 949.33 | Ahead |
| cristofani-life | 1,219.67 | easyaspi | 1,299.58 | Ahead |
| cristofani-sierpinski | 947.96 | easyaspi | 978.38 | Ahead |
| fabian-abc | 927.83 | easyaspi | 952.71 | Ahead |
| fabian-hello | 924.38 | easyaspi | 951.17 | Ahead |
| fabian-hello-short | 917.92 | easyaspi | 948.33 | Ahead |
| frerich-hello | 924.42 | easyaspi | 951.83 | Ahead |
| lukad-mulrun | 991.58 | tritium | 1,012.25 | Ahead |
| pablojorge-bizzfuzz | 953.88 | easyaspi | 969.71 | Close |
| pablojorge-test | 910.42 | easyaspi | 936.04 | Ahead |
| rdebath-Cellsize2 | 932.17 | easyaspi | 965.00 | Ahead |
| rdebath-Hello | 914.21 | easyaspi | 944.67 | Ahead |
| rdebath-PIdigits-orig | 954.92 | easyaspi | 982.67 | Ahead |
| rdebath-cell-max | 942.04 | easyaspi | 965.38 | Ahead |
| rdebath-cells30k | 951.50 | easyaspi | 981.12 | Ahead |
| rdebath-cristofd-misctest | 917.67 | easyaspi | 945.42 | Ahead |
| rdebath-div10 | 911.12 | easyaspi | 939.21 | Ahead |
| sange-QUINEBF1 | 939.58 | easyaspi | 960.75 | Ahead |
| sange-numwarp | 954.21 | easyaspi | 975.33 | Ahead |
| sange-triangle | 951.42 | easyaspi | 982.33 | Ahead |

[↑ Back to JIT results](#jit-results)
