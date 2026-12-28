# Minty

<p align="center">
  <img alt="License" src="https://img.shields.io/github/license/RobotMasterC/Minty">
  <img alt="MCU: STM32F072" src="https://img.shields.io/badge/MCU-STM32F072-03234B">
  <img alt="Firmware: Rust" src="https://img.shields.io/badge/firmware-Rust-orange">
  <img alt="PCB: KiCad" src="https://img.shields.io/badge/PCB-KiCad-314CB0">
  <img alt="Hackatime: " src="https://hackatime.hackclub.com/api/v1/badge/U08PZHZMXUH/repo/RobotMasterC/Minty">
</p>

<p align=center>
  <img width="400" alt="image" src="https://raw.githubusercontent.com/RobotMasterC/Minty/refs/heads/main/Images/logo.gif" /><br><br>
   A PCB business card with a neopixel matrix and NFC on it. Made for Hack Club <a href="https://advent.hackclub.com">Advent</a>!
</p>

## Schematic & PCB
### Images
#### PCB
<img width="574" alt="image" src="https://raw.githubusercontent.com/RobotMasterC/Minty/refs/heads/main/Images/PCB.png" />

#### Schematic
<img width="574" alt="image" src="https://raw.githubusercontent.com/RobotMasterC/Minty/refs/heads/main/Images/Schematic.png" />

### Files
- Schematic (PDF): [`PCB/Minty-Schem.pdf`](PCB/Minty-Schem.pdf)
- Gerbers: [`PCB/production/`](PCB/production/)


## Firmware
There are four firmware options *(More might be made later)*

- Snow or Rainbow [/Firmware/minty](/Firmware/minty/)
- Flappy Bird [Firmware/flappy](/Firmware/flappy/)
- Customizable scrolling text [Firmware/scroll](/Firmware/scroll/)
- Rotating Hack Club logo [Firmware/logo](/Firmware/logo) (Demo gif at the start!)

### Usage

1. Install the build tools (once):
   ```
   rustup target add thumbv6m-none-eabi
   rustup component add llvm-tools
   cargo install cargo-binutils
   ```
2. Build the program you want (swap `minty` for `flappy`, `scroll` or `logo`):
   ```
   cd Firmware/minty
   cargo build --release
   cargo objcopy --release -- -O binary card.bin
   ```
3. Plug in the card over USB-C.
4. Hold **BOOT0** (SW1), tap **RESET** (SW2), then let go of BOOT0.
5. Flash it:
   ```
   dfu-util -a 0 -s 0x08000000:leave -D card.bin
   ```

## NFC
With NFC Tools or some other software, write this NFC command, `A2:03:E1:10:6D:00,A2:04:03:04:D8:00,A2:05:00:00:FE:00`.\
This will format the chip and allow it to be written to.

## BOM

Full BOM: [`bom.csv`](bom.csv)

| Category              | Includes                                                           | Qty     | Cost (USD) |
| --------------------- | ------------------------------------------------------------------ | ------- | ---------- |
| Microcontroller & ICs | STM32F072, LiPo charger, NFC tag, 3.3V LDO, USB ESD, level shifter | 6       | $3.01      |
| LEDs                  | WS2812B RGB, Red, Yellow                                           | 66      | $3.39      |
| Capacitors            | 100nF, 220nF, 1µF, 4.7µF, 47µF                                     | 77      | $0.23      |
| Resistors             | 47Ω, 330Ω, 1kΩ, 5.1kΩ, 10kΩ, 100kΩ                                 | 8       | $0.01      |
| Connector & switches  | USB-C, slide switch, tactile buttons                               | 5       | $0.21      |
| Diode & MOSFET        | SS14 Schottky, P-MOSFET                                            | 2       | $0.03      |
| **Parts subtotal**    |                                                                    | **164** | **$6.88**  |
| PCBs (JLCPCB)         |                                                                    | 5       | $5.12      |
| **Total**             |                                                                    |         | **$12.00** |


