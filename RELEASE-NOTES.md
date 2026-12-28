# v0.53.116 — A World Without Edges

The v0.53.x line transforms Irondahl from a collection of connected local maps into a continuous, traversable world. Explore beyond authored locations, cross between outdoor areas and interiors, follow physical passages through caves, and reach frontier regions on foot. Transitions preserve the character's position and movement through the world, including authored paths with bends and elevation changes.

The world continues beyond the player's immediate surroundings. Roaming threats can pursue across connected areas, encounters in inactive areas advance through bounded world-time simulation, and ordinary NPCs can travel between locations along established routes. Generated terrain is reconstructed deterministically from compact generation records, while changes made during play remain part of the persistent world.

The surface World Map presents the geography around the character, labels only known locations, and shows physically discovered routes. Generic outdoor ground and cartographic terrain use deterministic biome/material presentation, complemented by authored environmental artwork for vegetation, rocks, crossings, terrain, and structures. The line also establishes a unified spatial-area model for outdoor, interior, and underground environments, with continuous physical movement and collision.

Saving now uses deliberate checkpoints after safe meditation, finalized character death, confirmed quit, application exit, and Android suspension. Starting a new game or loading another save while a life is active requires confirmation, making the loss of progress since the last checkpoint explicit.

**Save compatibility:** v0.53.116 uses gzip-compressed save format v11. Saves from earlier envelope versions, legacy uncompressed JSON saves, and saves using unsupported map-generator versions are not migrated and cannot be loaded. Start a new campaign when updating to this release.
