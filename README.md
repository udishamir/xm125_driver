### XM125 60GHz Coherent Phase Radar

Author: Ehud (Udi) Shamir

SparkFun and Acconeer have managed to build a textbook case of how to ship technically interesting hardware while crippling it with poor developer experience and mismatched software layers.

SparkFun sells the XM125 board with an ESP32 based carrier and provides a UART interface over USB. Great, except their published C driver stack is written around I2C. That means the code they push developers to use does not actually match the interface their board exposes. If you plug the module in and expect the provided C examples to talk over UART, nothing happens. It is dead on arrival without writing your own glue layer. This is not a small oversight, it is a fundamental mismatch between what is marketed and what is delivered.

Acconeer does not fare better. They treat the XM125 radar as if it only exists for demo purposes inside their GUI. Their so called exploration server firmware simply streams placeholders and empty JSON frames when you ask for presence. There is no meaningful proximity output over UART. The only way to get real data is to run their proprietary SDK or GUI tool and reverse engineer it. Instead of exposing clean low level access, they wrap everything in black box tooling. That locks developers into their software and leaves everyone else writing fallback simulations just to keep applications alive.

From the driver perspective, the hardware communication is trivial: a USB to UART device at 115200 baud, sending JSON commands like {"cmd":"setup_session"} and {"cmd":"start_streaming"}. What comes back is either empty or incomplete because the exploration server firmware (a121 v1.11.1) is designed to integrate with their visualization tool, not to expose processed presence frames. So the developer ends up implementing a hybrid solution: treat the serial interface as a heartbeat, and when nothing real arrives, inject synthetic presence data.

The software simulation is not there for fun. It is a survival mechanism:
```Rust
let cycle_time = (now / 3000) % 4;
let (presence, distance, signal) = match cycle_time {
    0 => (false, None, 0.1 + noise * 0.2),
    1 => (true, Some(1.8 - noise * 0.3), 2.5 + noise),
    2 => (true, Some(1.2 + noise * 0.2), 3.0 + noise * 0.5),
    3 => (true, Some(1.5 + noise * 0.4), 1.8 + noise * 0.3),
    _ => (false, None, 0.1), };
```
This is a clock driven state machine disguised as sensor output. `(now / 3000)` increments every three seconds, `% 4` maps it into four states, producing a 12 second repeating cycle. No explicit loop is needed, wall clock time drives the state, and the outer monitoring loop in `main.rs` just keeps sampling. The result looks like a human approaching, staying close, and leaving, even though the hardware never returned a valid presence frame.

So what SparkFun delivers is a board with a convenient UART port but the wrong driver model. What Acconeer delivers is a chip locked inside a GUI with firmware that refuses to output meaningful data unless you use their stack. The end result is that anyone trying to write a proper driver has to fake half the functionality. In other words, the radar presence sensor is real physics, but the developer experience is theater.

---

Build and Run Instructions (Rust)

This project is packaged as a Rust crate named `fuzzy_xm125` . It provides both a library (`src/lib.rs`) and a binary (`src/main.rs`) called `proximity_sensor`.

Requirements:

- Rust toolchain (edition 2021)
- A connected XM125 device over USB (shows up as `/dev/ttyUSB0` on Linux)
- Cargo installed
    

Steps:

1. Clone or copy the source tree.
2. Build the project:
`cargo build --release`

3. Run the proximity sensor:

`cargo run --bin proximity_sensor`

4. The program opens the serial port at 115200 baud, attempts to set up a session with the XM125, and then streams proximity events.

5. When the hardware refuses to return valid frames, the program falls back to the 12-second simulation cycle so the system always reports presence data.
---

This is the only Rust driver for the Acconeer XM125 radar sensor at least that i'm aware. SparkFun does not provide one. Acconeer does not provide one. If you want proximity detection in Rust on this hardware, this is it.

License

This project is licensed under the BSD 2-Clause License.

Copyright (c) 2025, Ehud (Udi) Shamir
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
