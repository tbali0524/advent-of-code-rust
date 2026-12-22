---
name: download-puzzle
description: Download an Advent of Code puzzle's statement and the its input. Use this skill when the user asks to download or get a puzzle, and also if you work on solving a puzzle, but you don't have the statement and input stored in the local repo yet.
---

# Instructions

- Open the web page [aoc-puzzle-page](https://adventofcode.com/{YYYY}/day/{D}), where `{YYYY}` is the puzzle Year and `{DD}` is the puzzle Day. ONLY in this URL, the Day is not padded to two digits.
- The __User__ must be logged in. If not, ask them to log in and reload the page before continue.
- The user is logged in if the page has a `[Log Out]` menu item in the top row, and not logged in if it has a `[Log In]` menu item.
- For the correct local filenames and locations refer to the "Repo structure" section in the agent instructions.
- Save the puzzle __statement__ in a local file.
    - First check is the statement file already exists. If it exist and contains both puzzle parts, then skip this step with all substeps altogether. If it exists but contains only Part 1 description, then append Part 2 description to the file if it is already available on the page.
    - Do not copy the page menu, Part 1 description starts from line `--- Day...`. Copy this line as well.
    - If Part 1 is not yet solved, Part 1 description ends before line `To begin, get your puzzle input.`. Do not copy this line.
    - If Part 1 is already solved, Part 1 description ends before line `Your puzzle answer was ...`. Do not copy this line.
    - If Part 1 is already solved, Part 2 description starts from `--- Part Two ---`. Copy this line as well.
    - If Part 2 is not yet solved, Part 2 description end before line `Answer: ... [Submit]`. Do not copy this line.
    - If Part 2 is already solved, Part 2 description ends before line `Your puzzle answer was ...`. Do not copy this line and any lines below.
- Download the puzzle __input__ from [input](https://adventofcode.com/{YYYY}/day/{D}/input), and save it in a local file. Skip this step if the input file already exists.
- Read the statement and extract any example inputs and save them in local file(s). Skip this step if the example input file(s) already exist(s).
- The puzzle __Title__ can be found in the first line of the Part 1 description: `--- Day {DD}: {Title} ---`. You can write this title in the `metadata()` section of the solution code when creating a solution code.
