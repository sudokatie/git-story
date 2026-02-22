# git-story

Turn your repo's history into a story worth reading.

Point it at any git repository, get a beautiful HTML visualization showing how the project evolved: chapters of development, contributors, releases, and activity patterns.

## Why This Exists

Git log is a firehose. GitHub Insights is... fine? But neither tells you the *story* of a codebase. When did things get intense? Who built what? Where are the quiet periods that hint at rewrites or burnout?

git-story analyzes your commit history and generates a narrative. It auto-detects "chapters" (founding period, growth spurts, quiet maintenance phases), tracks contributors, and visualizes activity over time. One command, one self-contained HTML file, no dependencies to install in the target repo.

## Features

- Interactive HTML timeline with D3.js visualization
- Auto-detected chapters based on commit patterns (Founding, Growth, Quiet, Burst, Maintenance)
- Contributor analysis with line changes
- Release tracking with changelogs extracted from conventional commits
- Multiple output formats: HTML, JSON, Markdown, SVG
- Filter by branch, author, path, or date range
- Config file support for team defaults
- Zero runtime dependencies in target repo

## Installation

```bash
cargo install git-story
```

Or build from source:

```bash
git clone https://github.com/sudokatie/git-story
cd git-story
cargo build --release
```

## Quick Start

```bash
# Generate a visual story of the current repo
git-story analyze

# Output to a specific file
git-story analyze -o project-story.html

# Quick summary to stdout
git-story summary

# List top contributors
git-story contributors

# Show detected chapters
git-story chapters
```

## Commands

### analyze

Generate a visual story of the repository.

```bash
git-story analyze [PATH] [OPTIONS]

Options:
  -o, --output <FILE>      Output file path
  -f, --format <FORMAT>    Output format: html, json, markdown, svg [default: html]
  -t, --theme <THEME>      Color theme: dark, light [default: dark]
  -b, --branch <BRANCH>    Branch to analyze
  -p, --path <PATH>        Filter by path prefix (can be repeated)
  -a, --author <AUTHOR>    Filter by author name or email (can be repeated)
      --since <DATE>       Only include commits after this date (YYYY-MM-DD)
      --until <DATE>       Only include commits before this date (YYYY-MM-DD)
      --title <TITLE>      Custom title for output
```

### summary

Print a quick summary of repository stats.

```bash
git-story summary [PATH]
```

### contributors

List contributors and their stats.

```bash
git-story contributors [PATH] [OPTIONS]

Options:
  -l, --limit <N>       Max contributors to show [default: 10]
  -f, --format <FORMAT> Output format: text, json [default: text]
```

### chapters

Show detected chapters in the repository's history.

```bash
git-story chapters [PATH] [OPTIONS]

Options:
  -f, --format <FORMAT> Output format: text, json [default: text]
```

### init

Create a config file with defaults.

```bash
git-story init [PATH] [OPTIONS]

Options:
  --force  Overwrite existing config
```

## Configuration

Create a `.git-story.toml` in your repo:

```toml
[output]
format = "html"
output_path = "docs/story.html"

[filters]
paths = ["src/"]
authors = []
since = "2023-01-01"

[chapters]
quiet_threshold = 0.2   # Below 20% of median = Quiet
burst_threshold = 2.0   # Above 200% of median = Burst
```

## Chapter Types

git-story automatically detects different phases of development:

- **Founding**: Early commits, few contributors, establishing foundations
- **Growth**: Rapid expansion, many features being added
- **Burst**: Intense development push (e.g., before a release)
- **Quiet**: Reduced activity, maintenance mode, or summer vacation
- **Maintenance**: Steady, consistent progress

## Output Formats

- **HTML**: Self-contained interactive visualization (default)
- **JSON**: Machine-readable data for further processing
- **Markdown**: Human-readable report for documentation
- **SVG**: Static timeline image for embedding

## Philosophy

1. One command should be enough for most cases
2. Output should be self-contained and portable
3. Analysis should surface patterns, not just aggregate numbers
4. The tool stays out of the target repo (no installing anything there)

## License

MIT

## Author

Katie

---

*Every repo has a story. This tool helps you read it.*
