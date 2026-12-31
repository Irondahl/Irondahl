# v0.53.142 — Continuous Ground

Irondahl's v0.53.x line establishes a continuous, traversable world. Travel beyond authored locations, cross between outdoor areas and interiors, follow physical passages through caves, and reach frontier regions on foot. Movement and transitions preserve the character's global position across the streamed world.

The streamed outdoor renderer now draws biome-appropriate terrain as a batched, elevation-following atlas mesh per active chunk. Adjacent tile edges share sampled positions, an opaque biome/material underlay fills transparent atlas margins at matching elevations, the ground continues beneath authored local tiles and through the spaces between locations, and viewport-derived chunk coverage reaches the visible camera corners. Sparse vegetation, rock formations, shoreline details, and crossing art remain deterministic in global coordinates without spawning a separate ground sprite for every streamed tile.

New Game now retains the fixed Narrow head structure in its full appearance catalogue, so the portrait preview receives its skin-recolourable base and the spatial preview receives its face placeholder. Gameplay resolves the same fixed head structure. The spatial face remains a geometric placeholder until dedicated directional face artwork is authored.

The line also brings persistent spatial areas, bounded world simulation, roaming threats, travelling NPCs, layered character appearance, and deliberate save checkpoints. The surface World Map presents the geography around the character while limiting location labels and routes to what the character knows.

**Save compatibility:** v0.53.142 uses gzip-compressed save format v11. Saves from earlier envelope versions, legacy uncompressed JSON saves, and saves using unsupported map-generator versions are not migrated and cannot be loaded. Start a new campaign when updating to this release.
