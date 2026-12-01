# Notes
A collection of things that I learned!

## Day 01
std::collections::HashMap
- `map.entry(id)` gets the number attatched
- `map.entry(id).or_default()` gets the number attatched or sets a new one to 0

Vec::with_capacity(capacity)
- Pre-allocates memory without doing the thing.
- Thought it was `capacity` length at first, but actually initializes at `len = 0`
- reallocates when `len > capacity`

sort_by_key()
- Ascending, and sorts by key of a tuple or something idk

Iter
- Always something new with this one huh.
- `iter().map(|thing| thing.0).product()` turns into iter, maps to number and takes product. wow.
