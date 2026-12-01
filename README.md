Generates random instances of the TSP problem with optional clustering using the .tsp file format.

The TSP file specification are based on [this](https://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp/tsp95.pdf) plus cooldown count and cooldown radius.

To save the output on a file just do
```sh
 > tspgen 67 > output.tsp
```

```sh
Usage: tspgen [OPTIONS] <POINTS>

Arguments:
  <POINTS>  Number of points

Options:
  -c, --clusters <CLUSTERS>
          Number of clusters [default: 0]
      --cluster-probability <CLUSTER_PROBABILITY>
          Probability that a point is in a cluster [0,1] [default: 0.67]
  -r, --cluster-radius <CLUSTER_RADIUS>
          Radius of a cluster [default: 5]
      --cooldown-count <COOLDOWN_COUNT>
          Time it takes for a point to cool down (MeMoCo SPECIFIC) [default: 3]
      --cooldown-radius <COOLDOWN_RADIUS>
          Cooldown radius (MeMoCo SPECIFIC) [default: 4]
  -x <X>
          Maximum allowed x value [default: 100]
  -y <Y>
          Maximum allowed y value [default: 50]
  -h, --help
          Print help
```