// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/PlanetGrid.java
//
// The Java object graph (tiles <-> corners <-> edges, with cycles) is stored as ids into the three arrays of the grid;
// a `-1` stands for `null`. `Ptile.tiles[k]` is `grid.tiles[id]`, and so on.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;

const X: f32 = -0.525731112119133606;
const Z: f32 = -0.850650808352039932;

fn i_tiles() -> [Vec3; 12] {
    [
        Vec3::new(-X, 0.0, Z),
        Vec3::new(X, 0.0, Z),
        Vec3::new(-X, 0.0, -Z),
        Vec3::new(X, 0.0, -Z),
        Vec3::new(0.0, Z, X),
        Vec3::new(0.0, Z, -X),
        Vec3::new(0.0, -Z, X),
        Vec3::new(0.0, -Z, -X),
        Vec3::new(Z, X, 0.0),
        Vec3::new(-Z, X, 0.0),
        Vec3::new(Z, -X, 0.0),
        Vec3::new(-Z, -X, 0.0),
    ]
}

const I_TILES_P: [[i32; 5]; 12] = [
    [9, 4, 1, 6, 11],
    [4, 8, 10, 6, 0],
    [11, 7, 3, 5, 9],
    [2, 7, 10, 8, 5],
    [9, 5, 8, 1, 0],
    [2, 3, 8, 4, 9],
    [0, 1, 10, 7, 11],
    [11, 6, 10, 3, 2],
    [5, 3, 10, 1, 4],
    [2, 5, 4, 0, 11],
    [3, 7, 6, 1, 8],
    [7, 2, 9, 0, 6],
];

thread_local! {
    static CACHE: RefCell<[Option<Rc<PlanetGrid>>; 10]> = const { RefCell::new([const { None }; 10]) };
}

#[derive(Clone)]
pub struct PlanetGrid {
    pub size: i32,
    pub tiles: Vec<Ptile>,
    pub corners: Vec<Corner>,
    pub edges: Vec<Edge>,
}

impl PlanetGrid {
    /// `PlanetGrid(int size)`
    fn new(size: i32) -> Self {
        let tiles = (0..Self::tile_count(size)).map(|i| Ptile::new(i, if i < 12 { 5 } else { 6 })).collect();
        let corners = (0..Self::corner_count(size)).map(Corner::new).collect();
        let edges = (0..Self::edge_count(size)).map(Edge::new).collect();
        Self { size, tiles, corners, edges }
    }

    /// `create(int size)`: grids are cached between calls.
    pub fn create(size: i32) -> Rc<PlanetGrid> {
        if size >= 0 && (size as usize) < 10 {
            if let Some(g) = CACHE.with(|c| c.borrow()[size as usize].clone()) {
                return g;
            }
        }

        let result = Rc::new(if size == 0 { Self::initial_grid() } else { Self::subdivided_grid(&Self::create(size - 1)) });

        if size >= 0 && (size as usize) < 10 {
            CACHE.with(|c| c.borrow_mut()[size as usize] = Some(result.clone()));
        }
        result
    }

    /// `initialGrid()`
    pub fn initial_grid() -> PlanetGrid {
        let mut grid = PlanetGrid::new(0);
        let it = i_tiles();

        for t in 0..grid.tiles.len() {
            grid.tiles[t].v = it[grid.tiles[t].id as usize];
            for k in 0..5 {
                grid.tiles[t].tiles[k] = I_TILES_P[grid.tiles[t].id as usize][k];
            }
        }
        for i in 0..5 {
            grid.add_corner(i as i32, 0, I_TILES_P[0][(i + 4) % 5], I_TILES_P[0][i]);
        }
        for i in 0..5 {
            grid.add_corner(i as i32 + 5, 3, I_TILES_P[3][(i + 4) % 5], I_TILES_P[3][i]);
        }
        grid.add_corner(10, 10, 1, 8);
        grid.add_corner(11, 1, 10, 6);
        grid.add_corner(12, 6, 10, 7);
        grid.add_corner(13, 6, 7, 11);
        grid.add_corner(14, 11, 7, 2);
        grid.add_corner(15, 11, 2, 9);
        grid.add_corner(16, 9, 2, 5);
        grid.add_corner(17, 9, 5, 4);
        grid.add_corner(18, 4, 5, 8);
        grid.add_corner(19, 4, 8, 1);

        // add corners to corners
        for ci in 0..grid.corners.len() {
            for k in 0..3 {
                let tk = grid.corners[ci].tiles[k];
                let p = (grid.pos_tile_corner(tk, ci as i32) + 1) % 5;
                grid.corners[ci].corners[k] = grid.tiles[tk as usize].corners[p as usize];
            }
        }
        // new edges
        let mut next_edge = 0;
        for ti in 0..grid.tiles.len() {
            for k in 0..5 {
                if grid.tiles[ti].edges[k] == -1 {
                    let other = I_TILES_P[grid.tiles[ti].id as usize][k];
                    grid.add_edge(next_edge, grid.tiles[ti].id, other);
                    next_edge += 1;
                }
            }
        }
        grid
    }

    /// `subdividedGrid(PlanetGrid prev)`
    pub fn subdivided_grid(prev: &PlanetGrid) -> PlanetGrid {
        let mut grid = PlanetGrid::new(prev.size + 1);

        let prev_tiles = prev.tiles.len() as i32;
        let prev_corners = prev.corners.len();

        // old tiles
        for i in 0..prev_tiles as usize {
            grid.tiles[i].v = prev.tiles[i].v;
            for k in 0..grid.tiles[i].edge_count as usize {
                grid.tiles[i].tiles[k] = prev.tiles[i].corners[k] + prev_tiles;
            }
        }
        // old corners become tiles
        for i in 0..prev_corners {
            let ti = i + prev_tiles as usize;
            grid.tiles[ti].v = prev.corners[i].v;
            for k in 0..3 {
                grid.tiles[ti].tiles[2 * k] = prev.corners[i].corners[k] + prev_tiles;
                grid.tiles[ti].tiles[2 * k + 1] = prev.corners[i].tiles[k];
            }
        }
        // new corners
        let mut next_corner = 0;
        for n in &prev.tiles {
            let t = n.id as usize;
            let ec = grid.tiles[t].edge_count;
            for k in 0..ec {
                let a = grid.tiles[t].tiles[((k + ec - 1) % ec) as usize];
                let b = grid.tiles[t].tiles[k as usize];
                grid.add_corner(next_corner, grid.tiles[t].id, a, b);
                next_corner += 1;
            }
        }
        // connect corners
        for ci in 0..grid.corners.len() {
            for k in 0..3 {
                let tk = grid.corners[ci].tiles[k];
                let ec = grid.tiles[tk as usize].edge_count;
                let p = (grid.pos_tile_corner(tk, ci as i32) + 1) % ec;
                grid.corners[ci].corners[k] = grid.tiles[tk as usize].corners[p as usize];
            }
        }
        // new edges
        let mut next_edge = 0;
        for ti in 0..grid.tiles.len() {
            for k in 0..grid.tiles[ti].edge_count as usize {
                if grid.tiles[ti].edges[k] == -1 {
                    let other = grid.tiles[ti].tiles[k];
                    grid.add_edge(next_edge, grid.tiles[ti].id, other);
                    next_edge += 1;
                }
            }
        }

        grid
    }

    /// `addCorner(int id, PlanetGrid grid, int t1, int t2, int t3)`
    fn add_corner(&mut self, id: i32, t1: i32, t2: i32, t3: i32) {
        let t = [t1, t2, t3];
        let mut v = Vec3::default();
        v.set(&self.tiles[t[0] as usize].v).add(&self.tiles[t[1] as usize].v).add(&self.tiles[t[2] as usize].v).nor();
        self.corners[id as usize].v = v;
        for i in 0..3 {
            let p = self.pos_tile_tile(t[i], t[(i + 2) % 3]);
            self.tiles[t[i] as usize].corners[p as usize] = id;
            self.corners[id as usize].tiles[i] = t[i];
        }
    }

    /// `addEdge(int id, PlanetGrid grid, int t1, int t2)`
    fn add_edge(&mut self, id: i32, t1: i32, t2: i32) {
        let t = [t1, t2];
        let p01 = self.pos_tile_tile(t[0], t[1]);
        let ec = self.tiles[t[0] as usize].edge_count;
        let c = [
            self.corners[self.tiles[t[0] as usize].corners[p01 as usize] as usize].id,
            self.corners[self.tiles[t[0] as usize].corners[((p01 + 1) % ec) as usize] as usize].id,
        ];
        for i in 0..2 {
            let p = self.pos_tile_tile(t[i], t[(i + 1) % 2]);
            self.tiles[t[i] as usize].edges[p as usize] = id;
            self.edges[id as usize].tiles[i] = t[i];
            let pc = self.pos_corner_corner(c[i], c[(i + 1) % 2]);
            self.corners[c[i] as usize].edges[pc as usize] = id;
            self.edges[id as usize].corners[i] = c[i];
        }
    }

    /// `pos(Ptile t, Ptile n)`
    fn pos_tile_tile(&self, t: i32, n: i32) -> i32 {
        let t = &self.tiles[t as usize];
        for i in 0..t.edge_count as usize {
            if t.tiles[i] == n {
                return i as i32;
            }
        }
        -1
    }

    /// `pos(Ptile t, Corner c)`
    fn pos_tile_corner(&self, t: i32, c: i32) -> i32 {
        let t = &self.tiles[t as usize];
        for i in 0..t.edge_count as usize {
            if t.corners[i] == c {
                return i as i32;
            }
        }
        -1
    }

    /// `pos(Corner c, Corner n)`
    fn pos_corner_corner(&self, c: i32, n: i32) -> i32 {
        let c = &self.corners[c as usize];
        for i in 0..3 {
            if c.corners[i] == n {
                return i as i32;
            }
        }
        -1
    }

    /// `tileCount(int size)`
    pub fn tile_count(size: i32) -> i32 {
        10 * Mathf::pow_int(3, size) + 2
    }

    /// `cornerCount(int size)`
    pub fn corner_count(size: i32) -> i32 {
        20 * Mathf::pow_int(3, size)
    }

    /// `edgeCount(int size)`
    pub fn edge_count(size: i32) -> i32 {
        30 * Mathf::pow_int(3, size)
    }
}

#[derive(Clone)]
pub struct Ptile {
    pub id: i32,
    pub edge_count: i32,
    /// Ids of the neighbouring tiles (`-1` = null).
    pub tiles: Vec<i32>,
    /// Ids of the corners (`-1` = null).
    pub corners: Vec<i32>,
    /// Ids of the edges (`-1` = null).
    pub edges: Vec<i32>,
    pub v: Vec3,
}

impl Ptile {
    /// `Ptile(int id, int edgeCount)`
    pub fn new(id: i32, edge_count: i32) -> Self {
        Self {
            id,
            edge_count,
            tiles: vec![-1; edge_count as usize],
            corners: vec![-1; edge_count as usize],
            edges: vec![-1; edge_count as usize],
            v: Vec3::default(),
        }
    }

    /// `Ptile.empty`
    pub fn empty() -> Self {
        Self::new(0, 0)
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        format!("Ptile{{id={} {}}}", self.id, self.v)
    }
}

#[derive(Clone)]
pub struct Corner {
    pub id: i32,
    pub tiles: [i32; 3],
    pub corners: [i32; 3],
    pub edges: [i32; 3],
    pub v: Vec3,
}

impl Corner {
    pub fn new(id: i32) -> Self {
        Self { id, tiles: [-1; 3], corners: [-1; 3], edges: [-1; 3], v: Vec3::default() }
    }
}

#[derive(Clone)]
pub struct Edge {
    pub id: i32,
    pub tiles: [i32; 2],
    pub corners: [i32; 2],
}

impl Edge {
    pub fn new(id: i32) -> Self {
        Self { id, tiles: [-1; 2], corners: [-1; 2] }
    }
}
