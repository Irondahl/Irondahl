# Android Lifecycle

## Quit sequence

Android Quit is owned by Bevy until the application has completed its application-level shutdown work:

1. The lifecycle system finalizes the quit checkpoint, or proceeds without saving only after the player explicitly chooses that option.
2. The audio manager pauses Verdandi's music transport and mutes the music, effects, and ambience buses.
3. Bevy emits `AppExit::Success`.
4. The Android lifecycle adapter observes `AppExit` and invokes `MainActivity.requestGameExit()` on the Java main thread.
5. The Activity marks this as an explicit process-termination request and calls `finishAndRemoveTask()`.
6. After `GameActivity.onDestroy()` and `MainActivity.onDestroy()` have returned, the Java main looper sends SIGTERM to the process.

Do not finish the Activity directly from gameplay input or before Bevy observes `AppExit`. The save and audio steps are application cleanup; a POSIX signal is not a substitute for them.

## Process termination

SIGTERM is the first process-level termination request because it can be caught or handled by code that deliberately installs a handler. It is sent only after the normal Bevy and Android teardown sequence has run. Signal handlers must not attempt to call Bevy, JNI, or general Java APIs; application cleanup belongs in the ordinary lifecycle path before `AppExit`.

A delayed 750 ms `Process.killProcess()` fallback remains scheduled after SIGTERM. It prevents an ignored or handled signal from leaving the old process alive indefinitely. If sending SIGTERM fails, the forceful fallback is invoked immediately. The fallback is intentionally retained rather than treating SIGTERM as a guarantee that the process has exited.

Activity destruction is not synonymous with an explicit game quit: Android may destroy an Activity for other lifecycle reasons. Therefore, `onDestroy()` may request process termination only when `requestGameExit()` previously marked an explicit Bevy `AppExit` request. Ordinary Activity destruction does not signal or kill the process.

## Why the process boundary remains

The native entry point in `src/lib.rs` initializes Bevy's process-global `ANDROID_APP` handle with `OnceLock::set`. There is no application-owned reset or replacement path after the Activity is destroyed. Keeping the process boundary avoids reusing that stale Activity handle when the launcher starts a new Activity.

This guard exists because earlier Android Quit changes caused a relaunch crash ([issue #313](https://github.com/Irondahl/Irondahl/issues/313)) and a subsequent splash-screen hang ([issue #329](https://github.com/Irondahl/Irondahl/issues/329)); the historical v0.51.14 fix explicitly retained deferred process termination. Remove the process-termination fallback only when the Bevy Android integration can safely replace its process-global app/activity handle and repeated Quit/relaunch cycles have been verified on device.
