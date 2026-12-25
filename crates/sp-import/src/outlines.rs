//! Turns the divisions of Natural Earth into the outlines of the regions of the game.
//!
//! The two sources divide countries in their own ways (France has departments in one and regions in the other), so names are not compared.
//! Each shape belongs to the region of most of the places inside it. Shapes of the same region are joined, and every border is simplified once,
//! for both sides.

use std::collections::{BTreeMap, HashMap, HashSet};

use sp_core::RegionId;
use sp_geo::Geography;
use sp_geo::shapes::{COAST, COUNTRY_BORDER, NOBODY, REGION_BORDER, Shapes};

use crate::decimal::decimal;
use crate::sources::{Files, Result, Row};

/// Longitude and latitude in hundred-thousandths of a degree.
type Point = (i32, i32);

/// How far a border may move when it is simplified: about 500 metres.
const TOLERANCE: i64 = 450;
/// Islands smaller than this are left out, unless the region has nothing else: about 2 square kilometres.
const SMALLEST: i64 = 1_600_000;

struct Shape {
    rings: Vec<Vec<Point>>,
    west: i32,
    east: i32,
    south: i32,
    north: i32,
}

pub fn build(files: &Files, world: &Geography, countries: &[Row]) -> Result<Shapes> {
    let (rows, bytes) = files.divisions()?;
    let shapes = shapefile(&bytes).ok_or("natural-earth-admin1.zip: the shapes are damaged")?;
    if rows.len() != shapes.len() {
        return Err("natural-earth-admin1.zip: the table and the shapes do not match".into());
    }
    let owners = owners(world, &rows, &shapes);

    // Every piece of outline between two points, with the regions at its sides. The same region at both sides is not a border any more.
    let mut sides: HashMap<(Point, Point), [Option<u32>; 2]> = HashMap::new();
    for (shape, owner) in shapes.iter().zip(&owners) {
        for (from, to) in shape.rings.iter().flat_map(|ring| pieces(ring)) {
            let side = sides.entry((from.min(to), from.max(to))).or_default();
            let place = usize::from(from > to);
            // A region already on this side means that two shapes overlap; the first one stays.
            side[place] = side[place].or(Some(*owner));
        }
    }
    sides.retain(|_, [left, right]| left != right);

    let kept = simplify(&sides);
    let mut out = Shapes::default();
    outlines(&shapes, &owners, &sides, &kept, &mut out);
    lines(&sides, &kept, world, &mut out);
    labels(world, &rows, &owners, countries, &mut out);
    Ok(out)
}

fn pieces(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    (0..ring.len()).map(|at| (ring[at], ring[(at + 1) % ring.len()])).filter(|(from, to)| from != to)
}

/// The region of each shape.
fn owners(world: &Geography, rows: &[Row], shapes: &[Shape]) -> Vec<u32> {
    let places = &world.localities;
    let region_of = |place: usize| world.municipalities.regions[places.municipalities[place].index()].0;
    // The world in squares of one degree, to compare each place only with the shapes around it.
    let mut squares: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (index, shape) in shapes.iter().enumerate() {
        for x in shape.west.div_euclid(100_000)..=shape.east.div_euclid(100_000) {
            for y in shape.south.div_euclid(100_000)..=shape.north.div_euclid(100_000) {
                squares.entry((x, y)).or_default().push(index);
            }
        }
    }
    let mut votes: Vec<BTreeMap<u32, u32>> = vec![BTreeMap::new(); shapes.len()];
    for place in 0..places.names.len() {
        let at = (places.longitudes[place], places.latitudes[place]);
        let around = squares.get(&(at.0.div_euclid(100_000), at.1.div_euclid(100_000))).into_iter().flatten();
        if let Some(&shape) = around.into_iter().find(|&&shape| contains(&shapes[shape], at)) {
            *votes[shape].entry(region_of(place)).or_default() += 1;
        }
    }
    let codes: HashMap<&str, usize> =
        world.countries.iter().enumerate().map(|(index, c)| (c.code.as_str(), index)).collect();
    rows.iter()
        .zip(shapes)
        .zip(votes)
        .map(|((row, shape), votes)| {
            // The first of the regions with most places. The keys are in order, so it is always the same one.
            let most = votes.iter().fold(None, |best: Option<(u32, u32)>, (&region, &count)| match best {
                Some((_, votes)) if votes >= count => best,
                _ => Some((region, count)),
            });
            if let Some((region, _)) = most {
                return region;
            }
            // Nobody lives there: the nearest place of the same country says.
            let country = row.get("iso_a2").and_then(|code| codes.get(code.as_str()));
            let middle = (
                (i64::from(shape.west) + i64::from(shape.east)) / 2,
                (i64::from(shape.south) + i64::from(shape.north)) / 2,
            );
            let far = |place: usize| {
                let (x, y) =
                    (i64::from(places.longitudes[place]) - middle.0, i64::from(places.latitudes[place]) - middle.1);
                x * x + y * y
            };
            let near = (0..places.names.len())
                .filter(|&place| {
                    country.is_none_or(|&country| world.regions[region_of(place) as usize].country.index() == country)
                })
                .min_by_key(|&place| far(place));
            near.map(region_of)
                .or_else(|| {
                    country.map(|&country| world.regions_of(sp_core::CountryId::from_index(country)).start as u32)
                })
                .unwrap_or(0)
        })
        .collect()
}

/// Counts how many times a line to the east crosses the outline: an odd number is inside.
fn contains(shape: &Shape, (x, y): Point) -> bool {
    if x < shape.west || x > shape.east || y < shape.south || y > shape.north {
        return false;
    }
    let mut inside = false;
    for ((ax, ay), (bx, by)) in shape.rings.iter().flat_map(|ring| pieces(ring)) {
        if (ay > y) != (by > y) {
            let (dx, dy) = (i64::from(bx) - i64::from(ax), i64::from(by) - i64::from(ay));
            let cross = (i64::from(x) - i64::from(ax)) * dy - (i64::from(y) - i64::from(ay)) * dx;
            // Exactly on the line is outside, so a point on a shared border has one owner.
            if if dy > 0 { cross < 0 } else { cross > 0 } {
                inside = !inside;
            }
        }
    }
    inside
}

fn neighbours(sides: &HashMap<(Point, Point), [Option<u32>; 2]>) -> BTreeMap<Point, Vec<Point>> {
    let mut near: BTreeMap<Point, Vec<Point>> = BTreeMap::new();
    for &(a, b) in sides.keys() {
        near.entry(a).or_default().push(b);
        near.entry(b).or_default().push(a);
    }
    for list in near.values_mut() {
        list.sort_unstable();
    }
    near
}

/// The borders as chains between the points where three or more of them meet, or where what they separate changes.
fn chains(sides: &HashMap<(Point, Point), [Option<u32>; 2]>) -> Vec<Vec<Point>> {
    let near = neighbours(sides);
    let what = |a: Point, b: Point| {
        let [left, right] = sides[&(a.min(b), a.max(b))];
        (left.min(right), left.max(right))
    };
    let is_end = |point: &Point| {
        let around = &near[point];
        around.len() != 2 || what(*point, around[0]) != what(*point, around[1])
    };
    let mut used: HashSet<(Point, Point)> = HashSet::new();
    let mut found = Vec::new();
    let mut follow = |start: Point, next: Point| {
        if !used.insert((start.min(next), start.max(next))) {
            return;
        }
        let mut chain = vec![start, next];
        let (mut before, mut at) = (start, next);
        while at != start && !is_end(&at) {
            let Some(&to) = near[&at].iter().find(|&&to| to != before) else { break };
            if !used.insert((at.min(to), at.max(to))) {
                break;
            }
            chain.push(to);
            (before, at) = (at, to);
        }
        found.push(chain);
    };
    for (&point, around) in near.iter().filter(|(point, _)| is_end(point)) {
        around.iter().for_each(|&next| follow(point, next));
    }
    // What is left are rings that meet nobody, such as islands.
    for (&point, around) in &near {
        around.iter().for_each(|&next| follow(point, next));
    }
    found
}

/// The points that stay. A point belongs to one chain only, so both sides of a border agree.
fn simplify(sides: &HashMap<(Point, Point), [Option<u32>; 2]>) -> HashSet<Point> {
    let mut kept = HashSet::new();
    for chain in chains(sides) {
        let last = chain.len() - 1;
        let mut parts = vec![(0, last)];
        if chain[0] == chain[last] {
            // A ring has no ends: its farthest point is the other one.
            let far = (1..last).max_by_key(|&at| length(chain[0], chain[at])).unwrap_or(0);
            parts = vec![(0, far), (far, last)];
            // Three points at least, or it would vanish.
            kept.extend([chain[far], chain[far / 2], chain[(far + last) / 2]]);
        }
        kept.extend([chain[0], chain[last]]);
        while let Some((from, to)) = parts.pop() {
            let farthest = (from + 1..to).map(|at| (distance(chain[at], chain[from], chain[to]), at)).max();
            if let Some((_, at)) = farthest.filter(|&(distance, _)| distance > TOLERANCE * TOLERANCE) {
                kept.insert(chain[at]);
                parts.extend([(from, at), (at, to)]);
            }
        }
    }
    kept
}

fn length(a: Point, b: Point) -> i64 {
    let (x, y) = (i64::from(a.0) - i64::from(b.0), i64::from(a.1) - i64::from(b.1));
    x * x + y * y
}

/// The square of the distance from a point to a segment.
fn distance(point: Point, a: Point, b: Point) -> i64 {
    let (dx, dy) = (i128::from(b.0) - i128::from(a.0), i128::from(b.1) - i128::from(a.1));
    let (px, py) = (i128::from(point.0) - i128::from(a.0), i128::from(point.1) - i128::from(a.1));
    let whole = dx * dx + dy * dy;
    let along = px * dx + py * dy;
    if whole == 0 || along <= 0 {
        return length(point, a);
    }
    if along >= whole {
        return length(point, b);
    }
    let cross = px * dy - py * dx;
    (cross * cross / whole) as i64
}

/// Joins the pieces that are still borders of each region into closed outlines.
fn outlines(
    shapes: &[Shape],
    owners: &[u32],
    sides: &HashMap<(Point, Point), [Option<u32>; 2]>,
    kept: &HashSet<Point>,
    out: &mut Shapes,
) {
    let mut by_region: BTreeMap<u32, BTreeMap<Point, Vec<Point>>> = BTreeMap::new();
    for (shape, &owner) in shapes.iter().zip(owners) {
        for (from, to) in shape.rings.iter().flat_map(|ring| pieces(ring)) {
            let Some(side) = sides.get(&(from.min(to), from.max(to))) else { continue };
            if side[usize::from(from > to)] == Some(owner) {
                let next = by_region.entry(owner).or_default().entry(from).or_default();
                if !next.contains(&to) {
                    next.push(to);
                }
            }
        }
    }
    for (region, mut next) in by_region {
        let mut rings: Vec<(i64, Vec<Point>)> = Vec::new();
        while let Some((&start, _)) = next.iter().find(|(_, to)| !to.is_empty()) {
            let mut ring = vec![start];
            let mut at = start;
            while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
                if to == start {
                    break;
                }
                ring.push(to);
                at = to;
            }
            next.retain(|_, to| !to.is_empty());
            ring.retain(|point| kept.contains(point));
            if ring.len() >= 3 {
                rings.push((area(&ring), ring));
            }
        }
        let largest = rings.iter().map(|(area, _)| area.abs()).max().unwrap_or(0);
        for (_, ring) in rings.into_iter().filter(|(area, _)| area.abs() >= SMALLEST || area.abs() == largest) {
            out.outline_regions.push(region);
            out.outline_points.push(ring.len() as u32);
            out.outlines.extend(ring.iter().flat_map(|&(x, y)| [x, y]));
        }
    }
}

/// Twice the area, positive when it goes counterclockwise.
fn area(ring: &[Point]) -> i64 {
    let cross: i128 =
        pieces(ring).map(|(a, b)| i128::from(a.0) * i128::from(b.1) - i128::from(b.0) * i128::from(a.1)).sum();
    i64::try_from(cross / 2).unwrap_or(i64::MAX)
}

fn lines(
    sides: &HashMap<(Point, Point), [Option<u32>; 2]>,
    kept: &HashSet<Point>,
    world: &Geography,
    out: &mut Shapes,
) {
    let country = |region: u32| world.regions[region as usize].country;
    for chain in chains(sides) {
        let around = sides[&(chain[0].min(chain[1]), chain[0].max(chain[1]))];
        let kind = match around {
            [Some(a), Some(b)] if country(a) == country(b) => REGION_BORDER,
            [Some(_), Some(_)] => COUNTRY_BORDER,
            _ => COAST,
        };
        let line: Vec<Point> = chain.into_iter().filter(|point| kept.contains(point)).collect();
        // The date line is the edge of the source and not a border.
        let edge =
            line.iter().all(|point| point.0.abs() >= 17_999_000) || line.iter().all(|point| point.1 <= -8_900_000);
        if line.len() >= 2 && !edge {
            out.line_kinds.push(kind);
            out.line_sides.extend(around.map(|region| region.unwrap_or(NOBODY)));
            out.line_points.push(line.len() as u32);
            out.lines.extend(line.iter().flat_map(|&(x, y)| [x, y]));
        }
    }
}

/// The point for the name of each region comes from its largest shape, and the one of each country from Natural Earth.
fn labels(world: &Geography, rows: &[Row], owners: &[u32], countries: &[Row], out: &mut Shapes) {
    let number = |row: &Row, column: &str| row.get(column).and_then(|text| decimal(text, 5)).unwrap_or(0) as i32;
    let mut room = vec![0_u32; world.regions.len()];
    let mut start = 0;
    for (&points, &region) in out.outline_points.iter().zip(&out.outline_regions) {
        let end = start + points as usize * 2;
        let ring: Vec<Point> = out.outlines[start..end].as_chunks::<2>().0.iter().map(|&[x, y]| (x, y)).collect();
        room[region as usize] += (area(&ring).unsigned_abs() / 10_000_000) as u32;
        start = end;
    }
    let mut best: Vec<Option<(i64, usize)>> = vec![None; world.regions.len()];
    for (index, (row, &owner)) in rows.iter().zip(owners).enumerate() {
        let size = row.get("area_sqkm").and_then(|text| decimal(text, 0)).unwrap_or(0);
        let known = &mut best[owner as usize];
        if known.is_none_or(|(largest, _)| size > largest) {
            *known = Some((size, index));
        }
    }
    let largest_place = |towns: std::ops::Range<usize>| {
        let places = towns.flat_map(|town| world.localities_of(sp_core::MunicipalityId::from_index(town)));
        let place = places.max_by_key(|&place| world.localities.populations[place]);
        place.map_or((0, 0), |place| (world.localities.longitudes[place], world.localities.latitudes[place]))
    };
    for (region, best) in best.iter().enumerate() {
        let id = RegionId::from_index(region);
        let at = match best {
            Some((_, row)) => (number(&rows[*row], "longitude"), number(&rows[*row], "latitude")),
            None => largest_place(world.municipalities_of_region(id)),
        };
        out.region_labels.extend([at.0, at.1]);
        // A code is a name only when one shape is the whole region.
        let alone = best.filter(|_| owners.iter().filter(|&&owner| owner as usize == region).count() == 1);
        let code = alone.and_then(|(_, row)| rows[row].get("postal")).filter(|code| (2..=3).contains(&code.len()));
        out.region_codes.push(code.cloned().unwrap_or_default());
    }
    for (country, id) in world.countries.iter().zip(world.country_ids()) {
        let row = countries.iter().find(|row| row.get("ISO_A2").is_some_and(|code| *code == country.code));
        let row = row.or_else(|| {
            let main = |row: &&Row| {
                row.get("ISO_A2_EH").is_some_and(|code| *code == country.code)
                    && row.get("TYPE").is_some_and(|t| t != "Dependency")
            };
            countries.iter().find(main)
        });
        let at = row.map_or_else(
            || largest_place(world.municipalities_of(id)),
            |row| (number(row, "LABEL_X"), number(row, "LABEL_Y")),
        );
        let color = row.and_then(|row| row.get("MAPCOLOR7")).and_then(|text| text.parse().ok()).unwrap_or(0);
        out.country_colors.push(color);
        out.country_labels.extend([at.0, at.1]);
        out.country_room.push(world.regions_of(id).map(|region| room[region]).sum());
    }
    out.region_room = room;
}

fn shapefile(bytes: &[u8]) -> Option<Vec<Shape>> {
    let long = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize);
    // The only decimals of the file. Rounding them to whole numbers is exact in every processor.
    let degree =
        |at: usize| Some((f64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?) * 100_000.0).round() as i32);
    let mut found = Vec::new();
    let mut at = 100;
    while at < bytes.len() {
        let body = at + 8;
        let size = u32::from_be_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize * 2;
        at = body + size;
        if long(body)? == 0 {
            found.push(Shape { rings: Vec::new(), west: 0, east: 0, south: 0, north: 0 });
            continue;
        }
        let (parts, points) = (long(body + 36)?, long(body + 40)?);
        let starts: Vec<usize> =
            (0..parts).map(|part| long(body + 44 + part * 4)).chain([Some(points)]).collect::<Option<_>>()?;
        let first = body + 44 + parts * 4;
        let mut rings = Vec::new();
        for ends in starts.windows(2) {
            let mut ring: Vec<Point> = (ends[0]..ends[1])
                .map(|point| Some((degree(first + point * 16)?, degree(first + point * 16 + 8)?)))
                .collect::<Option<_>>()?;
            ring.dedup();
            if ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            if ring.len() >= 3 {
                rings.push(ring);
            }
        }
        let all = || rings.iter().flatten();
        found.push(Shape {
            west: all().map(|p| p.0).min()?,
            east: all().map(|p| p.0).max()?,
            south: all().map(|p| p.1).min()?,
            north: all().map(|p| p.1).max()?,
            rings,
        });
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: i32, y: i32, size: i32) -> Vec<Point> {
        vec![(x, y), (x, y + size), (x + size, y + size), (x + size, y)]
    }

    #[test]
    fn a_point_is_inside_only_one_neighbour() {
        let shape = |ring: Vec<Point>| Shape {
            west: ring[0].0,
            east: ring[2].0,
            south: ring[0].1,
            north: ring[2].1,
            rings: vec![ring],
        };
        let (left, right) = (shape(square(0, 0, 10)), shape(square(10, 0, 10)));
        assert!(contains(&left, (5, 5)) && !contains(&right, (5, 5)));
        assert_ne!(contains(&left, (10, 5)), contains(&right, (10, 5)), "a point on the border has one owner");
        let ring = Shape { west: 0, east: 10, south: 0, north: 10, rings: vec![square(0, 0, 10), square(4, 4, 2)] };
        assert!(contains(&ring, (1, 1)) && !contains(&ring, (5, 5)), "a hole is outside");
    }

    #[test]
    fn a_straight_line_keeps_only_its_ends() {
        assert_eq!(distance((5, 3), (0, 0), (10, 0)), 9);
        assert_eq!(distance((-3, 4), (0, 0), (10, 0)), 25);
        assert_eq!(area(&[(0, 0), (10, 0), (10, 10), (0, 10)]), 100);
    }
}
