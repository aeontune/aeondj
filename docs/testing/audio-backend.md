# Audio backend verification · #4

First capture a [sanitized diagnostic](https://github.com/aeontune/aeondj/pull/32).
Record Windows console and redirected sessions independently. This procedure
requires an active two-deck fixture and a simultaneous capture interface.
The field diagnostic supplies only inventory and silent callback evidence.

## Timing, dropout and routing

1. Configure each implementation for the same hardware, sample rate, buffer
   request and workload. Record the negotiated format, actual buffer,
   runtime/commit and driver. Begin with two sources preloaded in bounded PCM.
2. Use synthetic short pulses at known beat times, with distinguishable
   pulse shapes per deck and a private cue marker. Report a sequence of
   at least 20 eight-second overlaps at the same BPM and gain settings.
   Synchronize simultaneous loopback channels to the same capture clock.
3. For each expected beat, correlate the two pulse shapes in the capture,
   calculate absolute separation from their target offset in milliseconds and
   report p50, p95 and worst error. Missing and duplicate pulses count as
   dropouts and are listed independently. Issue #4 proposes p95 ≤20 ms.
   For absolute latency, record a common external trigger or electrical
   reference together with loopback and subtract its measured offset.
4. Repeat while dragging a fader, resizing and minimizing the UI, rendering a
   second video window and removing that display. Monitor callback underruns,
   actual callback intervals and MIDI event-to-engine timing.
5. For a four-channel device, capture channels 1–2 and 3–4 as distinct stereo
   pairs. For separate devices, capture both pairs using the same clock for
   at least 20 minutes. Fit output-to-output pulse offset against elapsed
   time and report slope in ppm, residual jitter and missed events. An
   elapsed-time sample-count difference in the diagnostic does not establish
   physical drift.
6. Measure the private-only marker at Main and Monitor while toggling cue and
   changing the Cue/Master blend. Include a deliberately swapped control.
   Report each channel separately, record measurement noise floor and
   disconnect/reconnect Monitor and Main with audio running. Verify no cue
   leaks into Main and recovery requires the designated route.

## Format matrix

Use generated fixtures or authorized media for MP3, WAV, FLAC, M4A/AAC,
MP4 H.264/AAC and WebM. Exercise start, pause, seek, ±16% tempo, concurrent
playback, video minimization and display removal. Mark decoder, container,
streaming/seek limits and observed result for each OS and host.

Publish the sanitized dataset and tool versions alongside the outcome.
The [research log](../research/audio-midi-cast.md) records the current
virtual, offline and pending physical evidence.
