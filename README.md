# Minty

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
Currently there are 4 options

- Snow or Rainbow [/Firmware/minty](/Firmware/flappy/)
- Flappy Bird [Firmware/flappy](/Firmware/flappy/)
- Customizable scrolling text [Firmware/scroll](/Firmware/logo/)
- Rotating Hack Club logo [Firmware/logo](/Firmware/logo) (Demo gif at the start!)
*More might be made later*

### Usage 
1. Install the build tools (once):
   ```
   rustup target add thumbv6m-none-eabi
   rustup component add llvm-tools
   cargo install cargo-binutils
   ```
2. Build the binary:
   ```
   cd firmware
   cargo build --release
   cargo objcopy --release -- -O binary card.bin
   ```
3. Plug in the card over USB-C.
4. Hold **BOOT0** (SW1), tap **RESET** (SW2), then let go of BOOT0.
5. Flash it:
   ```
   dfu-util -a 0 -s 0x08000000:leave -D card.bin
   ```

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


| Designator                    | Quantity | LCSC Part # | Unit Cost (USD)       | Line Cost (USD) |
| ----------------------------- | -------- | ----------- | --------------------- | --------------- |
| PCB ( JLCPCB)                 | 5        | —           | —                     | $5.12           |
| 100nF Capacitor               | 69       | C14663      | $0.0021               | $0.1449         |
| 4.7uF Capacitor               | 3        | C154959     | $0.0054               | $0.0162         |
| 1uF Capacitor                 | 3        | C15849      | $0.0047               | $0.0141         |
| 47uF Capacitor                | 1        | C96123      | $0.0545               | $0.0545         |
| 220nF Capacitor               | 1        | C21120      | $0.0034               | $0.0034         |
| WS2812B-2020 RGB LED          | 64       | C52917434   | $0.0529               | $3.3856         |
| Red LED (charging)            | 1        | C2286       | $0.0036               | $0.0036         |
| Yellow LED (NFC)              | 1        | C2287       | $0.0052               | $0.0052         |
| Schottky Diode SS14           | 1        | C2480       | $0.0088               | $0.0088         |
| USB Type-C Connector          | 1        | C165948     | $0.0975               | $0.0975         |
| P-MOSFET                      | 1        | C5261054    | $0.0220               | $0.0220         |
| 10k Ohm Resistor              | 2        | C25804      | $0.0010               | $0.0020         |
| 330 Ohm Resistor              | 1        | C23138      | $0.0007               | $0.0007         |
| 5.1k Ohm Resistor             | 2        | C23186      | $0.0007               | $0.0014         |
| 1k Ohm Resistor               | 1        | C21190      | $0.0007               | $0.0007         |
| 100k Ohm Resistor             | 1        | C25803      | $0.0011               | $0.0011         |
| 47 Ohm Resistor               | 1        | C114623     | $0.0011               | $0.0011         |
| Slide Switch                  | 1        | C431540     | $0.0277               | $0.0277         |
| Tactile Button                | 3        | C720477     | $0.0278               | $0.0834         |
| Microcontroller STM32F072CBT6 | 1        | C81720      | $2.1786               | $2.1786         |
| USB ESD Protection            | 1        | C2827654    | $0.0251               | $0.0251         |
| Level Shifter Buffer          | 1        | C7394017    | $0.0238               | $0.0238         |
| LiPo Charger                  | 1        | C424093     | $0.4489               | $0.4489         |
| 3.3V LDO                      | 1        | C82942      | $0.0284               | $0.0284         |
| NFC Tag IC                    | 1        | C710403     | $0.3056               | $0.3056         |
| **Parts Subtotal**            | **165**  | —           | **$6.88 Without PCBs**|  **$12.00**     |
