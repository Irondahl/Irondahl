# v0.53.144 — Continuous Ground

Irondahl's v0.53.x line establishes a continuous, traversable world. Travel beyond authored locations, cross between outdoor areas and interiors, follow physical passages through caves, and reach frontier regions on foot. Movement and transitions preserve the character's global position across the streamed world.

The streamed outdoor renderer combines all active chunks into one elevation-following atlas mesh and one draw call. The atlas crop matches the 2:1 projected tile diamond, adjacent tiles share sampled edge positions, and the ground continues beneath authored local tiles and through the spaces between locations. Environmental decoration density is configurable in Options: Low (64), Mid (128, default), and High (256) details. The setting is saved across sessions and applies consistently on desktop and Android.

New Game now retains the fixed Narrow head structure in its full appearance catalogue, so the portrait preview receives its skin-recolourable base and the spatial preview receives its face placeholder. Gameplay resolves the same fixed head structure. The spatial face remains a geometric placeholder until dedicated directional face artwork is authored.

The line also brings persistent spatial areas, bounded world simulation, roaming threats, travelling NPCs, layered character appearance, and deliberate save checkpoints. The surface World Map presents the geography around the character while limiting location labels and routes to what the character knows.

**Save compatibility:** v0.53.143 uses gzip-compressed save format v11. Saves from earlier envelope versions, legacy uncompressed JSON saves, and saves using unsupported map-generator versions are not migrated and cannot be loaded. Start a new campaign when updating to this release.

The Graphics options present all three environmental detail budgets in one compact Details limit row. Shared interface updates avoid repeated work after controls settle, preserve scroll snapshots without per-frame allocations, and reduce duplicated glyphs in the text contour pass.
