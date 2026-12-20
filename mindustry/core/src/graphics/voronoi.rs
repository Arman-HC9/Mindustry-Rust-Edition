// port of: Mindustry-160.8/core/src/mindustry/graphics/Voronoi.java

//! Fortune's algorithm. The Java object graph (`Site`, `Halfedge`, `Edge` with mutual references compared by identity) is kept
//! in arenas indexed by `usize`; an index equality is the Java reference equality.

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::float_compare;
use arc_core::struct_::seq::Seq;

const LE: i32 = 0;
const RE: i32 = 1;

/// `Voronoi.Site`
#[derive(Clone, Default)]
struct Site {
    coord: Vec2,
    sitenbr: i32,
}

/// `Voronoi.Halfedge`
#[derive(Clone, Default)]
struct Halfedge {
    el_left: Option<usize>,
    el_right: Option<usize>,
    el_edge: Option<usize>,
    deleted: bool,
    el_pm: i32,
    vertex: Option<usize>,
    ystar: f32,
    pq_next: Option<usize>,
}

/// `Voronoi.GraphEdge`
#[derive(Clone, Copy, Default, Debug)]
pub struct GraphEdge {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub site1: i32,
    pub site2: i32,
}

/// `Voronoi.Edge`
#[derive(Clone, Default)]
struct Edge {
    a: f32,
    b: f32,
    c: f32,
    ep: [Option<usize>; 2],
    reg: [usize; 2],
    edgenbr: i32,
}

/// `Voronoi`
pub struct Voronoi {
    siteidx: usize,
    sites: Vec<usize>,
    nsites: usize,
    border_min_x: f32,
    border_max_x: f32,
    border_min_y: f32,
    border_max_y: f32,
    ymin: f32,
    deltay: f32,
    nvertices: i32,
    nedges: i32,
    bottomsite: usize,
    pq_count: i32,
    pq_min: i32,
    pq_hash_size: i32,
    pq_hash: Vec<usize>,
    el_hash_size: i32,
    el_hash: Vec<Option<usize>>,
    all_edges: Seq<GraphEdge>,
    min_distance_between_sites: f32,
    site_arena: Vec<Site>,
    he_arena: Vec<Halfedge>,
    edge_arena: Vec<Edge>,
}

impl Voronoi {
    /// `Voronoi.generate(Vec2[] values, float minX, float maxX, float minY, float maxY)`
    pub fn generate(values: &[Vec2], min_x: f32, max_x: f32, min_y: f32, max_y: f32) -> Seq<GraphEdge> {
        let mut v = Voronoi {
            siteidx: 0,
            sites: Vec::new(),
            nsites: 0,
            border_min_x: 0.0,
            border_max_x: 0.0,
            border_min_y: 0.0,
            border_max_y: 0.0,
            ymin: 0.0,
            deltay: 0.0,
            nvertices: 0,
            nedges: 0,
            bottomsite: 0,
            pq_count: 0,
            pq_min: 0,
            pq_hash_size: 0,
            pq_hash: Vec::new(),
            el_hash_size: 0,
            el_hash: Vec::new(),
            all_edges: Seq::new(),
            min_distance_between_sites: 1.0,
            site_arena: Vec::new(),
            he_arena: Vec::new(),
            edge_arena: Vec::new(),
        };
        v.generate_voronoi(values, min_x, max_x, min_y, max_y)
    }

    fn new_site(&mut self) -> usize {
        self.site_arena.push(Site::default());
        self.site_arena.len() - 1
    }

    fn generate_voronoi(&mut self, values: &[Vec2], mut min_x: f32, mut max_x: f32, mut min_y: f32, mut max_y: f32) -> Seq<GraphEdge> {
        self.all_edges = Seq::new();

        self.nsites = values.len();

        let sn = self.nsites as f32 + 4.0;
        let rtsites = (sn as f64).sqrt() as i32;

        let first = values[0];
        let mut xmin = first.x;
        self.ymin = first.y;
        let mut xmax = first.x;
        let mut ymax = first.y;
        for (i, val) in values.iter().enumerate() {
            let s = self.new_site();
            self.site_arena[s].coord = Vec2::new(val.x, val.y);
            self.site_arena[s].sitenbr = i as i32;
            self.sites.push(s);

            if val.x < xmin {
                xmin = val.x;
            } else if val.x > xmax {
                xmax = val.x;
            }

            if val.y < self.ymin {
                self.ymin = val.y;
            } else if val.y > ymax {
                ymax = val.y;
            }
        }

        {
            let arena = &self.site_arena;
            // stable merge sort like `Arrays.sort`
            self.sites.sort_by(|&p1, &p2| {
                let (s1, s2) = (&arena[p1].coord, &arena[p2].coord);
                if s1.y < s2.y {
                    return std::cmp::Ordering::Less;
                }
                if s1.y > s2.y {
                    return std::cmp::Ordering::Greater;
                }
                float_compare(s1.x, s2.x).cmp(&0)
            });
        }

        self.deltay = ymax - self.ymin;
        let deltax = xmax - xmin;

        // Check bounding box inputs - if mins are bigger than maxes, swap them
        if min_x > max_x {
            std::mem::swap(&mut min_x, &mut max_x);
        }
        if min_y > max_y {
            std::mem::swap(&mut min_y, &mut max_y);
        }
        self.border_min_x = min_x;
        self.border_min_y = min_y;
        self.border_max_x = max_x;
        self.border_max_y = max_y;

        self.siteidx = 0;

        self.pq_count = 0;
        self.pq_min = 0;
        self.pq_hash_size = 4 * rtsites;
        self.pq_hash = Vec::with_capacity(self.pq_hash_size as usize);

        for _ in 0..self.pq_hash_size {
            self.he_arena.push(Halfedge::default());
            self.pq_hash.push(self.he_arena.len() - 1);
        }
        self.el_hash_size = 2 * rtsites;
        self.el_hash = vec![None; self.el_hash_size as usize];

        let el_leftend = self.new_he(None, 0);
        let el_rightend = self.new_he(None, 0);
        self.he_arena[el_leftend].el_left = None;
        self.he_arena[el_leftend].el_right = Some(el_rightend);
        self.he_arena[el_rightend].el_left = Some(el_leftend);
        self.he_arena[el_rightend].el_right = None;
        self.el_hash[0] = Some(el_leftend);
        self.el_hash[(self.el_hash_size - 1) as usize] = Some(el_rightend);

        self.bottomsite = self.next().expect("site");
        let mut newsite = self.next();
        let mut newintstar = Vec2::default();

        loop {
            if self.pq_count != 0 {
                while self.he_arena[self.pq_hash[self.pq_min as usize]].pq_next.is_none() {
                    self.pq_min += 1;
                }
                let n = self.he_arena[self.pq_hash[self.pq_min as usize]].pq_next.unwrap();
                let vx = self.site_arena[self.he_arena[n].vertex.unwrap()].coord.x;
                newintstar = Vec2::new(vx, self.he_arena[n].ystar);
            }

            let (ns_x, ns_y) = match newsite {
                Some(s) => (self.site_arena[s].coord.x, self.site_arena[s].coord.y),
                None => (0.0, 0.0),
            };

            if newsite.is_some() && (self.pq_count == 0 || ns_y < newintstar.y || (ns_y == newintstar.y && ns_x < newintstar.x)) {
                let ns = newsite.unwrap();
                let mut bucket = ((ns_x - xmin) / deltax * self.el_hash_size as f32) as i32;

                if bucket < 0 {
                    bucket = 0;
                }
                if bucket >= self.el_hash_size {
                    bucket = self.el_hash_size - 1;
                }

                let mut he = self.get_hash(bucket);
                if he.is_none() {
                    for i in 1..self.el_hash_size {
                        he = self.get_hash(bucket - i);
                        if he.is_some() {
                            break;
                        }
                        he = self.get_hash(bucket + i);
                        if he.is_some() {
                            break;
                        }
                    }
                }
                let mut he = he.expect("halfedge");
                let coord = self.site_arena[ns].coord;
                if he == el_leftend || (he != el_rightend && self.right(he, &coord)) {
                    loop {
                        he = self.he_arena[he].el_right.unwrap();
                        if !(he != el_rightend && self.right(he, &coord)) {
                            break;
                        }
                    }
                    he = self.he_arena[he].el_left.unwrap();
                } else {
                    loop {
                        he = self.he_arena[he].el_left.unwrap();
                        if !(he != el_leftend && !self.right(he, &coord)) {
                            break;
                        }
                    }
                }

                if bucket > 0 && bucket < self.el_hash_size - 1 {
                    self.el_hash[bucket as usize] = Some(he);
                }
                let mut lbnd = he;
                let rbnd = self.he_arena[lbnd].el_right.unwrap();

                let bot = self.rightreg(lbnd);
                let e = self.bisect(bot, ns);

                let mut bisector = self.new_he(Some(e), LE);
                self.insert(lbnd, bisector);

                if let Some(p) = self.intersect(lbnd, bisector) {
                    self.pqdelete(lbnd);
                    let off = self.site_arena[p].coord.dst(&self.site_arena[ns].coord);
                    self.pqinsert(lbnd, p, off);
                }
                lbnd = bisector;
                bisector = self.new_he(Some(e), RE);
                self.insert(lbnd, bisector);

                if let Some(p) = self.intersect(bisector, rbnd) {
                    let off = self.site_arena[p].coord.dst(&self.site_arena[ns].coord);
                    self.pqinsert(bisector, p, off);
                }
                newsite = self.next();
            } else if self.pq_count != 0 {
                let curr = self.he_arena[self.pq_hash[self.pq_min as usize]].pq_next.unwrap();
                let curr_next = self.he_arena[curr].pq_next;
                let ph = self.pq_hash[self.pq_min as usize];
                self.he_arena[ph].pq_next = curr_next;
                self.pq_count -= 1;
                let lbnd = curr;
                let llbnd = self.he_arena[lbnd].el_left.unwrap();
                let rbnd = self.he_arena[lbnd].el_right.unwrap();
                let rrbnd = self.he_arena[rbnd].el_right.unwrap();
                let mut bot = self.left_reg(lbnd);
                let mut top = self.rightreg(rbnd);

                let v = self.he_arena[lbnd].vertex.unwrap();
                self.site_arena[v].sitenbr = self.nvertices;
                self.nvertices += 1;
                let (le, lpm) = (self.he_arena[lbnd].el_edge.unwrap(), self.he_arena[lbnd].el_pm);
                self.endpoint(le, lpm, v);
                let (re, rpm) = (self.he_arena[rbnd].el_edge.unwrap(), self.he_arena[rbnd].el_pm);
                self.endpoint(re, rpm, v);
                self.delete(lbnd);
                self.pqdelete(rbnd);
                self.delete(rbnd);
                let mut pm = LE;

                if self.site_arena[bot].coord.y > self.site_arena[top].coord.y {
                    std::mem::swap(&mut bot, &mut top);
                    pm = RE;
                }

                let e = self.bisect(bot, top);
                let bisector = self.new_he(Some(e), pm);
                self.insert(llbnd, bisector);
                self.endpoint(e, RE - pm, v);

                if let Some(p) = self.intersect(llbnd, bisector) {
                    self.pqdelete(llbnd);
                    let off = self.site_arena[p].coord.dst(&self.site_arena[bot].coord);
                    self.pqinsert(llbnd, p, off);
                }

                if let Some(p) = self.intersect(bisector, rrbnd) {
                    let off = self.site_arena[p].coord.dst(&self.site_arena[bot].coord);
                    self.pqinsert(bisector, p, off);
                }
            } else {
                break;
            }
        }

        let mut lbnd = self.he_arena[el_leftend].el_right.unwrap();
        while lbnd != el_rightend {
            let e = self.he_arena[lbnd].el_edge.unwrap();
            self.clip_line(e);
            lbnd = self.he_arena[lbnd].el_right.unwrap();
        }

        std::mem::take(&mut self.all_edges)
    }

    fn next(&mut self) -> Option<usize> {
        if self.siteidx < self.nsites {
            self.siteidx += 1;
            Some(self.sites[self.siteidx - 1])
        } else {
            None
        }
    }

    fn bisect(&mut self, s1: usize, s2: usize) -> usize {
        // store the sites that this edge is bisecting
        // to begin with, there are no endpoints on the bisector - it goes to infinity
        let mut newedge = Edge { reg: [s1, s2], ep: [None, None], ..Default::default() };

        let (c1, c2) = (self.site_arena[s1].coord, self.site_arena[s2].coord);
        // get the difference in x dist between the sites
        let dx = c2.x - c1.x;
        let dy = c2.y - c1.y;
        // make sure that the difference in positive
        let adx = if dx > 0.0 { dx } else { -dx };
        let ady = if dy > 0.0 { dy } else { -dy };
        newedge.c = c1.x * dx + c1.y * dy + (dx * dx + dy * dy) * 0.5; // get the slope of the line

        if adx > ady {
            newedge.a = 1.0;
            newedge.b = dy / dx;
            newedge.c /= dx; // set formula of line, with x fixed to 1
        } else {
            newedge.b = 1.0;
            newedge.a = dx / dy;
            newedge.c /= dy; // set formula of line, with y fixed to 1
        }

        newedge.edgenbr = self.nedges;

        self.nedges += 1;
        self.edge_arena.push(newedge);
        self.edge_arena.len() - 1
    }

    fn pqbucket(&mut self, he: usize) -> i32 {
        let mut bucket = ((self.he_arena[he].ystar - self.ymin) / self.deltay * self.pq_hash_size as f32) as i32;
        if bucket < 0 {
            bucket = 0;
        }
        if bucket >= self.pq_hash_size {
            bucket = self.pq_hash_size - 1;
        }
        if bucket < self.pq_min {
            self.pq_min = bucket;
        }
        bucket
    }

    // push the HalfEdge into the ordered linked list of vertices
    fn pqinsert(&mut self, he: usize, v: usize, offset: f32) {
        self.he_arena[he].vertex = Some(v);
        self.he_arena[he].ystar = v_y(&self.site_arena, v) + offset;
        let b = self.pqbucket(he);
        let mut last = self.pq_hash[b as usize];
        while let Some(next) = self.he_arena[last].pq_next {
            let (hy, ny) = (self.he_arena[he].ystar, self.he_arena[next].ystar);
            let vx = self.site_arena[v].coord.x;
            let nvx = self.site_arena[self.he_arena[next].vertex.unwrap()].coord.x;
            if hy > ny || (hy == ny && vx > nvx) {
                last = next;
            } else {
                break;
            }
        }
        self.he_arena[he].pq_next = self.he_arena[last].pq_next;
        self.he_arena[last].pq_next = Some(he);
        self.pq_count += 1;
    }

    // remove the HalfEdge from the list of vertices
    fn pqdelete(&mut self, he: usize) {
        if self.he_arena[he].vertex.is_some() {
            let b = self.pqbucket(he);
            let mut last = self.pq_hash[b as usize];
            while self.he_arena[last].pq_next != Some(he) {
                last = self.he_arena[last].pq_next.unwrap();
            }

            self.he_arena[last].pq_next = self.he_arena[he].pq_next;
            self.pq_count -= 1;
            self.he_arena[he].vertex = None;
        }
    }

    fn new_he(&mut self, e: Option<usize>, pm: i32) -> usize {
        self.he_arena.push(Halfedge { el_edge: e, el_pm: pm, pq_next: None, vertex: None, ..Default::default() });
        self.he_arena.len() - 1
    }

    fn left_reg(&self, he: usize) -> usize {
        let Some(e) = self.he_arena[he].el_edge else { return self.bottomsite };
        if self.he_arena[he].el_pm == LE {
            self.edge_arena[e].reg[LE as usize]
        } else {
            self.edge_arena[e].reg[RE as usize]
        }
    }

    fn insert(&mut self, lb: usize, new_he: usize) {
        self.he_arena[new_he].el_left = Some(lb);
        let lb_right = self.he_arena[lb].el_right;
        self.he_arena[new_he].el_right = lb_right;
        self.he_arena[lb_right.unwrap()].el_left = Some(new_he);
        self.he_arena[lb].el_right = Some(new_he);
    }

    /// This delete routine can't reclaim node, since pointers from hash table may be present.
    fn delete(&mut self, he: usize) {
        let (l, r) = (self.he_arena[he].el_left.unwrap(), self.he_arena[he].el_right.unwrap());
        self.he_arena[l].el_right = Some(r);
        self.he_arena[r].el_left = Some(l);
        self.he_arena[he].deleted = true;
    }

    /// Get entry from hash table, pruning any deleted nodes
    fn get_hash(&mut self, b: i32) -> Option<usize> {
        if b < 0 || b >= self.el_hash_size {
            return None;
        }
        let he = self.el_hash[b as usize];
        match he {
            None => None,
            Some(h) if !self.he_arena[h].deleted => Some(h),
            Some(_) => {
                // Hash table points to deleted half edge. Patch as necessary.
                self.el_hash[b as usize] = None;
                None
            }
        }
    }

    fn clip_line(&mut self, ei: usize) {
        let e = self.edge_arena[ei].clone();

        let mut x1 = self.site_arena[e.reg[0]].coord.x;
        let mut x2 = self.site_arena[e.reg[1]].coord.x;
        let mut y1 = self.site_arena[e.reg[0]].coord.y;
        let mut y2 = self.site_arena[e.reg[1]].coord.y;

        // if the distance between the two points this line was created from is
        // less than the square root of 2, then ignore it
        if ((((x2 - x1) * (x2 - x1)) + ((y2 - y1) * (y2 - y1))) as f64).sqrt() < self.min_distance_between_sites as f64 {
            return;
        }
        let pxmin = self.border_min_x;
        let pxmax = self.border_max_x;
        let pymin = self.border_min_y;
        let pymax = self.border_max_y;

        let (s1, s2) = if e.a == 1.0 && e.b >= 0.0 { (e.ep[1], e.ep[0]) } else { (e.ep[0], e.ep[1]) };

        if e.a == 1.0 {
            y1 = pymin;
            if let Some(s) = s1 {
                if self.site_arena[s].coord.y > pymin {
                    y1 = self.site_arena[s].coord.y;
                }
            }
            if y1 > pymax {
                y1 = pymax;
            }
            x1 = e.c - e.b * y1;
            y2 = pymax;
            if let Some(s) = s2 {
                if self.site_arena[s].coord.y < pymax {
                    y2 = self.site_arena[s].coord.y;
                }
            }

            if y2 < pymin {
                y2 = pymin;
            }
            x2 = e.c - e.b * y2;
            if ((x1 > pxmax) & (x2 > pxmax)) | ((x1 < pxmin) & (x2 < pxmin)) {
                return;
            }
            if x1 > pxmax {
                x1 = pxmax;
                y1 = (e.c - x1) / e.b;
            }
            if x1 < pxmin {
                x1 = pxmin;
                y1 = (e.c - x1) / e.b;
            }
            if x2 > pxmax {
                x2 = pxmax;
                y2 = (e.c - x2) / e.b;
            }
            if x2 < pxmin {
                x2 = pxmin;
                y2 = (e.c - x2) / e.b;
            }
        } else {
            x1 = pxmin;
            if let Some(s) = s1 {
                if self.site_arena[s].coord.x > pxmin {
                    x1 = self.site_arena[s].coord.x;
                }
            }
            if x1 > pxmax {
                x1 = pxmax;
            }
            y1 = e.c - e.a * x1;
            x2 = pxmax;
            if let Some(s) = s2 {
                if self.site_arena[s].coord.x < pxmax {
                    x2 = self.site_arena[s].coord.x;
                }
            }
            if x2 < pxmin {
                x2 = pxmin;
            }
            y2 = e.c - e.a * x2;
            if ((y1 > pymax) & (y2 > pymax)) | ((y1 < pymin) & (y2 < pymin)) {
                return;
            }
            if y1 > pymax {
                y1 = pymax;
                x1 = (e.c - y1) / e.a;
            }
            if y1 < pymin {
                y1 = pymin;
                x1 = (e.c - y1) / e.a;
            }
            if y2 > pymax {
                y2 = pymax;
                x2 = (e.c - y2) / e.a;
            }
            if y2 < pymin {
                y2 = pymin;
                x2 = (e.c - y2) / e.a;
            }
        }

        self.all_edges.add(GraphEdge { x1, y1, x2, y2, site1: self.site_arena[e.reg[0]].sitenbr, site2: self.site_arena[e.reg[1]].sitenbr });
    }

    fn endpoint(&mut self, e: usize, lr: i32, s: usize) {
        self.edge_arena[e].ep[lr as usize] = Some(s);
        if self.edge_arena[e].ep[(RE - lr) as usize].is_none() {
            return;
        }
        self.clip_line(e);
    }

    fn right(&self, el: usize, p: &Vec2) -> bool {
        let e = &self.edge_arena[self.he_arena[el].el_edge.unwrap()];
        let topsite = self.site_arena[e.reg[1]].coord;
        let right_of = p.x > topsite.x;
        let pm = self.he_arena[el].el_pm;
        if right_of && pm == LE {
            return true;
        }
        if !right_of && pm == RE {
            return false;
        }

        let above;
        if e.a == 1.0 {
            let dyp = p.y - topsite.y;
            let dxp = p.x - topsite.x;
            let mut fast = false;
            let mut ab;
            if (!right_of & (e.b < 0.0)) | (right_of & (e.b >= 0.0)) {
                ab = dyp >= e.b * dxp;
                fast = ab;
            } else {
                ab = p.x + p.y * e.b > e.c;
                if e.b < 0.0 {
                    ab = !ab;
                }
                if !ab {
                    fast = true;
                }
            }
            if !fast {
                let dxs = topsite.x - self.site_arena[e.reg[0]].coord.x;
                // the right side mixes float and double operands (`1.0` is a double literal)
                let lhs = (e.b * (dxp * dxp - dyp * dyp)) as f64;
                let rhs = ((dxs * dyp) as f64) * (1.0 + 2.0 * (dxp as f64) / (dxs as f64) + (e.b * e.b) as f64);
                ab = lhs < rhs;
                if e.b < 0.0 {
                    ab = !ab;
                }
            }
            above = ab;
        } else {
            let yl = e.c - e.a * p.x;
            let t1 = p.y - yl;
            let t2 = p.x - topsite.x;
            let t3 = yl - topsite.y;
            above = t1 * t1 > t2 * t2 + t3 * t3;
        }
        (pm == LE) == above
    }

    fn rightreg(&self, he: usize) -> usize {
        let Some(e) = self.he_arena[he].el_edge else { return self.bottomsite };

        if self.he_arena[he].el_pm == LE {
            self.edge_arena[e].reg[RE as usize]
        } else {
            self.edge_arena[e].reg[LE as usize]
        }
    }

    fn intersect(&mut self, el1: usize, el2: usize) -> Option<usize> {
        let (e1i, e2i) = (self.he_arena[el1].el_edge, self.he_arena[el2].el_edge);
        let (e1i, e2i) = (e1i?, e2i?);
        let (e1, e2) = (self.edge_arena[e1i].clone(), self.edge_arena[e2i].clone());

        if e1.reg[1] == e2.reg[1] {
            return None;
        }

        let d = e1.a * e2.b - e1.b * e2.a;
        if -1.0e-10f64 < d as f64 && (d as f64) < 1.0e-10f64 {
            return None;
        }

        let xint = (e1.c * e2.b - e2.c * e1.b) / d;
        let yint = (e2.c * e1.a - e1.c * e2.a) / d;

        let (r1, r2) = (self.site_arena[e1.reg[1]].coord, self.site_arena[e2.reg[1]].coord);
        let (el, e) = if r1.y < r2.y || (r1.y == r2.y && r1.x < r2.x) { (el1, &e1) } else { (el2, &e2) };

        let right_of_site = xint >= self.site_arena[e.reg[1]].coord.x;
        let pm = self.he_arena[el].el_pm;
        if (right_of_site && pm == LE) || (!right_of_site && pm == RE) {
            return None;
        }

        let v = self.new_site();
        self.site_arena[v].coord.x = xint;
        self.site_arena[v].coord.y = yint;
        Some(v)
    }
}

fn v_y(arena: &[Site], v: usize) -> f32 {
    arena[v].coord.y
}
