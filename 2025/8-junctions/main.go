package main

import (
	"advent-of-code/util"
	_ "embed"
	"fmt"
	"math"
	"slices"
	"strings"
)

//go:embed input.txt
var input string

const loopCount = 1000

func main() {
	var points []junction
	var point [3]int
	var groups [][2]int
	var i, j int
	for n, l := range strings.Split(input, "\n") {
		i = strings.IndexByte(l, ',')
		j = strings.LastIndexByte(l, ',')
		point = [3]int{
			util.MustAtoi(l[:i]),
			util.MustAtoi(l[i+1 : j]),
			util.MustAtoi(l[j+1:]),
		}

		points = append(points, junction{point, n, map[*junction]float64{}})
		groups = append(groups, [2]int{n, 1})
	}

	distances := make([]distance, 0, len(points)*len(points))
	var dist float64
	var j1, j2 int
	for i = range points {
		for j = i + 1; j < len(points); j++ {
			dist = points[i].DistanceTo(&points[j])
			distances = append(distances, distance{&points[i], &points[j], dist})
		}
	}

	slices.SortFunc(distances, func(a, b distance) int {
		return int(a.dist - b.dist)
	})

	for i = range distances {
		j1 = distances[i].j1.group
		j2 = distances[i].j2.group
		if j1 == j2 {
			continue
		}

		// Move all points from group 2 to group 1
		for j = range points {
			if points[j].group == j2 {
				points[j].group = j1
			}
		}

		// Update group totals
		groups[j1][1] += groups[j2][1]
		groups[j2][1] = 0

		// Part 1
		if i == loopCount-1 {
			g2 := slices.Clone(groups)
			slices.SortFunc(g2, func(a, b [2]int) int {
				return b[1] - a[1]
			})
			fmt.Println(g2[0][1] * g2[1][1] * g2[2][1])
		}

		// Part 2
		if groups[j1][1] == len(points) {
			fmt.Println(distances[i].j1.point[0] * distances[i].j2.point[0])
			break
		}
	}
}

type junction struct {
	point [3]int
	group int
	cache map[*junction]float64
}

func (j *junction) DistanceTo(k *junction) float64 {
	_, ok := j.cache[k]
	if !ok {
		j.cache[k] = math.Sqrt(float64(util.IntPow(j.point[0]-k.point[0], 2) + util.IntPow(j.point[1]-k.point[1], 2) + util.IntPow(j.point[2]-k.point[2], 2)))
	}

	return j.cache[k]
}

type distance struct {
	j1, j2 *junction
	dist   float64
}
