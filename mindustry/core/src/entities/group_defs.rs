// port of: Mindustry-160.8/core/src/mindustry/entities/GroupDefs.java

//! The entity groups, read by the entity generator (`Groups`): compiled out like the Java class, which only carries
//! annotations.

#[cfg(any())]
pub struct GroupDefs<G> {
    #[group_def(Entityc; exclude = [Unitc, PowerGraphUpdaterc, Bulletc, EffectStatec, Playerc], update = true)]
    all: G,
    #[group_def(EffectStatec)]
    effect: G,
    #[group_def(Playerc; mapping = true)]
    player: G,
    #[group_def(Bulletc; spatial = true, collide = true)]
    bullet: G,
    #[group_def(Unitc; spatial = true, mapping = true)]
    unit: G,
    #[group_def(Buildingc; update = true)]
    build: G,
    #[group_def(Syncc; mapping = true)]
    sync: G,
    #[group_def(Drawc)]
    draw: G,
    #[group_def(WeatherStatec)]
    weather: G,
    #[group_def(PowerGraphUpdaterc)]
    power_graph: G,
}
