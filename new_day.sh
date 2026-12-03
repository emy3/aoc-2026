#!/bin/bash

# this script creates a new day

day=$(printf "%02d" $1)

cp src/bin/day01.rs src/bin/day$day.rs
touch inputs/$day.txt
sed -i "s/read_input(1)/read_input($1)/" "src/bin/day$day.rs"
echo "Day $day created!"
