package main

import (
	_ "embed"
	"fmt"
	"math"
	"slices"
	"strings"
)

//go:embed input.txt
var input string

const (
	splitter = math.MaxInt
)

func main() {
	var grid [][]int

	var x, y int
	var tmp int
	line := make([]int, strings.IndexByte(input, '\n'))
	for _, l := range strings.Split(input, "\n") {
		for x = range l {
			tmp = int(l[x])
			if tmp == '.' {
				tmp = 0
			} else if tmp == '^' {
				tmp = splitter
			}

			line[x] = tmp
		}

		grid = append(grid, slices.Clone(line))
	}

	var splitCount int
	for y = range grid {
		if y == 0 {
			continue
		}

		for x = range grid[y] {
			if grid[y-1][x] == 'S' {
				grid[y][x] = 1
				break
			}

			if grid[y][x] == splitter {
				if grid[y-1][x] > 0 {
					splitCount++
					if x > 0 {
						grid[y][x-1] += grid[y-1][x]
					}
					if x < len(grid[y])-1 {
						grid[y][x+1] += grid[y-1][x]
					}
				}
			} else if grid[y-1][x] != splitter {
				grid[y][x] += grid[y-1][x]
			}
		}
	}

	var timelines int
	for _, x = range grid[len(grid)-1] {
		timelines += x
	}

	fmt.Println(splitCount)
	fmt.Println(timelines)
}
