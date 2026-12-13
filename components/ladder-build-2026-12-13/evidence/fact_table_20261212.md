# Fact Table — DDR3 Verification Pipeline (2026-12-12)

| Факт | Источник | Время |
|---|---|---|
| Bitstream generated via fasm2frames→xc7frames2bit | build/fpga/alinx_ax7203_ddr3/gateware/ | 2026-12-13 09:32 UTC |
| Bitstream loaded to FPGA SRAM via openFPGALoader | /dev/cu.usbserial-1330 | 2026-12-13 09:35 UTC |
| UART capture attempted at 115200 baud | capture_uart.py | 2026-12-13 09:38 UTC |
| UART capture attempted at 160000 baud | capture_uart.py | 2026-12-13 09:38 UTC |
| UART capture result: 0 bytes received | evidence/ddr3_test.log | 2026-12-13 09:38 UTC |
| FPGA detected via JTAG (IDCODE 0x3636093) | openFPGALoader --detect | 2026-12-13 09:35 UTC |
| Board: ALINX AX7203, Artix-7 XC7A200T | HARDWARE_FACTS.md | 2026-12-13 |
| ChipDB verified: xc7a200tfbg484-2.bin SHA256 4f45ff80... | build/fpga/openxc7/chipdb/ | 2026-12-12 |
| Design under test: m5_enhanced (nextpnr-xilinx P&R) | build/fpga/alinx_ax7203_ddr3/gateware/ | 2026-12-13 |
| Disk space free before build: 9.9 GiB | df -h /System/Volumes/Data | 2026-12-13 09:30 UTC |
| Disk space free after build: 9.9 GiB | df -h /System/Volumes/Data | 2026-12-13 09:32 UTC |
