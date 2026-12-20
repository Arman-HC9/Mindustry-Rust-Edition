//! Oracle for PlanetGrid (golden: oracle/golden/PlanetGridOracle.txt).
use mindustry::graphics::g3d::planet_grid::PlanetGrid;
use std::rc::Rc;

const GOLDEN: &str = include_str!("../../../oracle/golden/PlanetGridOracle.txt");

fn ids(a: &[i32]) -> String {
    a.iter().map(|i| if *i < 0 { " null".to_string() } else { format!(" {}", i) }).collect()
}

#[test]
fn oracle_planet_grid() {
    let mut out = String::new();
    for size in 0..=3 {
        let g = PlanetGrid::create(size);
        out.push_str(&format!("grid {} {} {} {} same={}\n", size, g.tiles.len(), g.corners.len(), g.edges.len(), Rc::ptr_eq(&PlanetGrid::create(size), &g)));
        for t in &g.tiles {
            out.push_str(&format!("t {} {} {} |{} |{} |{}\n", t.id, t.edge_count, t.v, ids(&t.tiles), ids(&t.corners), ids(&t.edges)));
        }
        for c in &g.corners {
            out.push_str(&format!("c {} {} |{} |{} |{}\n", c.id, c.v, ids(&c.tiles), ids(&c.corners), ids(&c.edges)));
        }
        for e in &g.edges {
            out.push_str(&format!("e {} |{} |{}\n", e.id, ids(&e.tiles), ids(&e.corners)));
        }
    }
    out.push_str(&format!("{}\n", PlanetGrid::create(1).tiles[3].java_to_string()));
    let got: Vec<&str> = out.lines().collect();
    let want: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(got.len(), want.len());
    for (i, (a, b)) in got.iter().zip(want.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}
