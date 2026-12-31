# v0.53.141 — The Living Ground

Irondahl's v0.53.x line establishes a continuous, traversable world. Travel beyond authored locations, cross between outdoor areas and interiors, follow physical passages through caves, and reach frontier regions on foot. Movement and transitions preserve the character's global position across the streamed world.

The world is shaped by deterministic geography. Regional terrain, climate, rivers, coastlines, and elevation inform the surface map and local exploration. Authored environmental artwork now continues through the streamed spaces between locations, with biome-appropriate ground, sparse vegetation and rock formations, shoreline details, and physical crossing art. Continuous ground coverage prevents empty backdrops and visible holes where local tile elevation meets the sampled landscape.

The line also brings persistent spatial areas, bounded world simulation, roaming threats, travelling NPCs, layered character appearance, and deliberate save checkpoints. The surface World Map presents the geography around the character while limiting location labels and routes to what the character knows.

**Save compatibility:** v0.53.141 uses gzip-compressed save format v11. Saves from earlier envelope versions, legacy uncompressed JSON saves, and saves using unsupported map-generator versions are not migrated and cannot be loaded. Start a new campaign when updating to this release.
