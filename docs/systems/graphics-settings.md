# Graphics settings

## Ownership and persistence

GraphicsSettings is the single owner of player graphics preferences. It is loaded during Bevy application setup and stored in graphics_settings.json under the game configuration directory. Writes use the same atomic-file approach as interface and audio preferences. Missing or unreadable settings fall back to defaults.

## Environmental detail

The current setting controls the combined maximum number of decorative outdoor detail sprites spawned across streamed outdoor space and authored local-map terrain:

| Setting | Detail budget | Default |
|---|---:|---|
| Low | 64 | |
| Mid | 128 | Yes |
| High | 256 | |

The budget covers decorative vegetation, rocks, and shoreline details. It does not reduce the terrain atlas mesh, change ground coverage, alter collision or walkability, or change gameplay simulation. The same values apply on desktop and Android; the player chooses the trade-off rather than having it imposed by the operating system.

The preference is changed from Options → Graphics in one `Details limit` row with Low (64), Mid (128), and High (256) choices. It takes effect on the next spatial scene presentation update.
