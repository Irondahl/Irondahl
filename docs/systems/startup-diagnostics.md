# Startup diagnostics and shutdown

This document records the current Crashview integration and the ordering required for a clean application shutdown. The broader supervisor and safe-mode behavior remains a target design in [Startup Recovery and Safe Mode](../design/startup-recovery-and-safe-mode.md).

## Startup detection

- `crashview::init` runs at the beginning of `lib::run`, before game-storage initialization, mod setup, logging, or Bevy startup. If a previous run left a report, the Crashview viewer is shown before the normal game starts.
- Bevy forwards structured logs through `crashview::log_layer`.
- `CrashviewHealthyPlugin` marks the normal application healthy. In Crashview's startup-sentinel mode, this clears the startup marker once the game has reached its healthy state.
- A process failure before healthy startup leaves the marker in place so the next launch can report the interrupted run.

## Clean application exit

Bevy's application-exit path owns the clean-shutdown transition:

1. A confirmed in-game Quit writes `AppExit::Success` only after its required save succeeds. A failed confirmed-quit save keeps the game open.
2. The `Last` schedule runs the ordinary application-exit save system.
3. `mark_crashview_clean_exit_on_app_exit` runs after that save system and clears Crashview's sentinel.
4. On Android, the Activity-finish adapter then calls `MainActivity.requestGameExit()`.
5. `MainActivity` finishes and removes its task. Its `onDestroy` callback defers process termination until the Android lifecycle callback has unwound.

The ordering is intentional. Android's final process termination is a deliberate lifecycle workaround for the process-global Bevy Android application handle; it must happen only after Crashview has been told that Bevy exited normally. Otherwise, the next launch can misclassify that expected termination as an unclean exit.

The clean-exit marker is removed only when Bevy emits an application-exit event. Android suspension or a forced termination during startup does not use this path, so the startup sentinel continues to detect interrupted startup.

## Scope

This integration provides startup-interruption reporting and log capture through Crashview. It is not the full Bevy-independent startup supervisor, fallback interface, or safe-mode recovery flow described in the design specification. Native crashes and operating-system process kills cannot be caught reliably in the terminating process; the sentinel provides next-launch evidence instead.
