# FileAtlas

Create an interactive, standalone HTML report of folder sizes with a Rust command line tool.

## Features

- Browse folders and their relative sizes.
- Filter item names and navigate through breadcrumbs.
- Export a report that opens directly in a browser.
- Choose how many directory levels appear in the report.

## Run

```sh
cargo run --release --locked -- ./my-folder --output report.html --depth 4
```

Open `report.html` in your browser. The report uses logical file sizes. It skips symbolic links and items that cannot be read. Sizes include descendants beyond the selected display depth.

## Options

```text
fileatlas <DIRECTORY> [--output report.html] [--depth 4]
```

The depth range is 1 to 20. The default output is `file-atlas.html` in the current directory.

## License

MIT. See [LICENSE](LICENSE).

## AI assistance

AI tools assisted with code and documentation for this project. I apologize for not making that clear earlier.
