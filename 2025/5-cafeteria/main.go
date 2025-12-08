package main

import (
	"advent-of-code/util"
	_ "embed"
	"fmt"
	"slices"
	"strings"
)

//go:embed input.txt
var input string

func main() {
	var count, i int
	var ranges [][2]int

	var parseIngredients bool
	for _, l := range strings.Split(input, "\n") {
		if l == "" {
			parseIngredients = true
			ranges = optimizeRanges(ranges)
			continue
		}

		if parseIngredients {
			if isFreshIngredient(ranges, util.MustAtoi(l)) {
				count++
			}
		} else {
			i = strings.IndexByte(l, '-')
			ranges = append(ranges, [2]int{
				util.MustAtoi(l[:i]),
				util.MustAtoi(l[i+1:]),
			})
		}
	}

	fmt.Println(count)

	// Count all possible fresh ingredients
	count = 0
	for i = range ranges {
		count += ranges[i][1] - ranges[i][0] + 1
	}
	fmt.Println(count)
}

func optimizeRanges(ranges [][2]int) [][2]int {
	var n [][2]int

	// Sort the existing range by its starting index
	slices.SortFunc(ranges, func(a, b [2]int) int {
		return a[0] - b[0]
	})

	for i := range ranges {
		if i == 0 { // First element is free
			n = append(n, ranges[0])
			continue
		}

		// Does this element overlap the previous range?
		if ranges[i][0] <= n[len(n)-1][1] {
			if ranges[i][1] >= n[len(n)-1][1] {
				n[len(n)-1][1] = ranges[i][1]
			}
		} else {
			n = append(n, ranges[i])
		}
	}

	return n
}

func isFreshIngredient(ranges [][2]int, target int) bool {
	for i := range ranges {
		if target >= ranges[i][0] && target <= ranges[i][1] {
			return true
		}
	}

	return false
}
