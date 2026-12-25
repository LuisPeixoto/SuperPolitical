# 0008. Real data enters through one program, into one package

**Status:** accepted, phase 2.

## Situation

DAD-09 asks for one automated process, with no value edited by hand. Some sources change every day at the same address, so a list of addresses
does not say what a game was built from.

## Decision

- `tools/fetch-data.mjs` downloads the sources, each pinned by size and SHA-256. The exact files are kept as an archive in a release of this
  repository, because GeoNames publishes a new file every day at the same address. The licences allow it, with credit.
- `sp-import` reads them and writes `data/world.pack`, the only file the game needs. It uses integers only, so everyone gets the same bytes; the
  pipeline builds it again and compares.
- **Every value knows where it came from**: source, year, method and confidence (official, estimated or generated).
- **What is missing is estimated from the level above**, and the parts always add up to the whole.
- The municipal level is not the same division in every country. The program picks the most detailed one that covers at least 90% of the
  places; `data/rules/levels.json` corrects it where the local government is another one. Countries without that division get municipalities
  around their towns.
- Rules that are not statistics (terms, elections, fiscal years, names of people) are in `data/rules/`, readable by anyone.

## Cost

The package is in the repository (a few megabytes) and changes only when the data does.
