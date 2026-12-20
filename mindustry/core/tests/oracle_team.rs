//! Oracle for mindustry.game.Team (golden: oracle/golden/TeamOracle.txt): the 256 teams of the class initializer.
use mindustry::game::team::Team;

const GOLDEN: &str = include_str!("../../../oracle/golden/TeamOracle.txt");

#[test]
fn teams_match_java() {
    let mut out = Vec::new();
    for t in Team::all().iter().map(|t| t.unwrap()) {
        out.push(format!(
            "{} {} {} {} {} {} {} {}",
            t.id,
            t.name.borrow(),
            t.color.get(),
            t.palettei[0].get(),
            t.palettei[1].get(),
            t.palettei[2].get(),
            t.has_palette.get(),
            t.ignore_unit_cap.get()
        ));
    }
    let base: Vec<String> = Team::base_teams().iter().map(|t| t.unwrap().name.borrow().clone()).collect();
    out.push(format!("baseTeams {}", base.join(" ")));
    out.push(format!("get {} {}", Team::get(-1).name.borrow(), Team::get(258).name.borrow()));
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
