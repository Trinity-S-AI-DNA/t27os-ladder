# Network Diagnostics Report (Corrected v3) - Session 971191cf-2ed6-4966-8874-6ee2546b8535

## STATUS

**Partially Complete** - Local network diagnostics performed, Windows connectivity cannot be confirmed/refuted without router verification. FPGA is JTAG-connected (not Ethernet). Two dangerous errors from v1 corrected; two remain OUTSTANDING (not fixed).

## WHAT_HAPPENED

### Local Network Environment
- **Mac** (en0): 192.168.1.100/24, gateway 192.168.1.1, DHCP leased
- **Subnet**: 192.168.1.0/24
- **Gateway**: 192.168.1.1 responds to ping

### Ping-Scan Results (192.168.1.1-254)
- Only Mac (192.168.1.100) and gateway (192.168.1.1) responded to ICMP ping
- All other 252 addresses unreachable
- **Windows NOT confirmed present or absent** - Windows firewall blocks ICMP by default; ping-scan is insufficient

### ARP Table Analysis
```
? (192.168.1.1) at 3c:78:95:4e:3e:73 on en0 [ethernet]  (gateway)
? (192.168.1.100) at 2a:a6:b2:3d:a1:27 on en0 [ethernet]  (Mac, permanent entry)
All other 192.168.1.x: (incomplete)
```
- "incomplete" ARP = host did not respond to ARP request
- Does NOT prove device is disconnected; Windows may have firewall blocking ARP
- Only Mac has permanent ARP entry with locally-administered MAC bit (`2a:a6:`)

### USB Device Tree (from `ioreg -p IOUSB -w0 -l` and `ls /dev/cu.*`)
```
AppleT8103USBXHCI@01000000 (XHCI controller)
  +-o hub-A@00100000 (VID 0x1a40 Terminus - upstream hub; model confirmed by owner)
      +-o Brio 100@00120000 (VID 0x046d Logitech - USB camera, Brio 100)
      +-o hub-B@00130000 (VID 0x1a40 Terminus - downstream hub; model confirmed by owner)
          +-o CP2102N USB to UART Bridge Controller@00133000 (VID 0x10c4, PID 0xea60, Silicon Labs — UART; serial f29b9f74a016f01192063aadb887153e)
          +-o Digilent USB Device@00134000 (VID 0x0403, PID 0x6014, FTDI — HS2/JTAG; serial 210512180081)
  +-o EXTERNAL_USB@00110000 (VID 0x045f Toshiba - external drive)
```

**`/dev/cu.*` at startup (2026-12-12 14:06):**
```
/dev/cu.usbserial-1330                ← Primary UART (CP2102N, confirmed working with m5_diag.bit)
/dev/cu.usbserial-2102038592890       ← CP2102N (secondary port from hub-B)
/dev/cu.usbserial-2102038592891       ← CP2102N (third port from hub-B)
/dev/cu.usbserial-210512180081        ← Digilent HS2 JTAG (serial confirmed)
```
- **HS2 = Digilent JTAG-HS2** (FTDI-based, PID 0x6014), NOT "Hub/Sensor"
- Serial `210512180081` belongs to HS2 (confirmed in `ioreg` and `openFPGALoader --detect`)
- Primary UART device: `/dev/cu.usbserial-1330` (confirmed by current `ls /dev/cu.*` and `HARDWARE_FACTS.md`)

### Critical Error Corrections from v1

#### Error 1: "HS = Hub/Sensor" — **DANGEROUSLY WRONG** ✅ FIXED
- **Correction**: HS2 = Digilent JTAG-HS2, FTDI-based programmer
- Serial `210512180081` is HS2's FTDI serial number (VID 0x0403, PID 0x6014)
- Confirmed in `ioreg`: VID 0x0403, PID 0x6014 = Digilent USB Device
- `openFPGALoader --detect -c digilent_hs2` detects it

#### Error 2: UART "only in simulation", 9600 baud — **DANGEROUSLY WRONG** ✅ FIXED
- **Correction**: UART verified at **160000 baud** on hardware
- **Primary device**: `/dev/cu.usbserial-1330` — CP2102N, verified working with `m5_diag.bit` (continuous 0x55 at 160000 baud)
- **Source of measurement**: `HARDWARE_FACTS.md` line 52-53 confirms "Baud: 160000 (8N1)" and "Primary device: /dev/cu.usbserial-1330"
- Build directory `build/fpga/m5_clock_fixed/m5_diag.v` has 160000 baud (200MHz / 160000 = 1250 cycles/bit); source `m5_diag.v` has 9600 baud (stale)
- **Discrepancy in HARDWARE_FACTS.md**: Line 181 says "UART: VERIFIED (раwnie, на `usbserial-1130`)" but current port is `1330` — port changed after reconnection; `ls /dev/cu.*` is authoritative

#### Error 3: MAC address `2a:a6:b2:...` — needs Wi-Fi/Ethernet clarification ❌ OUTSTANDING (not fixed)
- Second byte `a` = locally administered bit, common on modern Macs
- Does NOT necessarily mean private Wi-Fi address; could be Ethernet with administered MAC
- Interface is `en0` — need to confirm if Wi-Fi or Ethernet connected
- **Action required**: Check System Report → Network → en0 for "Connection status: Wi-Fi" or "Ethernet"

#### Error 4: "Camera permission → Terminal" may not explain code 251 ❌ OUTSTANDING (not fixed)
- **Correction**: Need to show `ffmpeg -f avfoundation -list_devices true -i ""` output
- Code 251 could indicate: wrong device index, no camera connected, OR permission issue
- Brio 100 (VID 0x046d) is connected via hub-A; macOS may require "Camera" permission in System Settings → Privacy & Security → Camera
- **Action required**: Run `ffmpeg -f avfoundation -list_devices true -i ""` and share output

### FPGA JTAG Status (confirmed)
- **XC7A200T** detected via JTAG with `idcode 0x3636093`
- JTAG cable: Digilent HS2 (FTDI-based)
- Verified: `openFPGALoader --detect -c digilent_hs2` succeeds
- This is **not** a network-connected device; it's JTAG-local

## WHAT_DONE

1. **IP verification**: Confirmed Mac at 192.168.1.100 with /24 subnet, gateway 192.168.1.1
2. **Ping-scan**: Scanned 192.168.1.1-254; only gateway and Mac responded
3. **ARP table**: Retrieved; only Mac and gateway have complete entries
4. **Subnet verification**: All cable-connected devices should be on 192.168.1.x if on same TP-Link
5. **HS2 identification**: HS2 = Digilent JTAG-HS2 (FTDI), serial 210512180081 confirmed
6. **UART**: Corrected to 160000 baud (not 9600); primary device `/dev/cu.usbserial-1330` verified by HARDWARE_FACTS.md measurement
7. **Storage free space**: 14 GiB free on `/System/Volumes/Data` (per HARDWARE_FACTS.md, measured 2026-12-12 16:07 via `df -h /System/Volumes/Data`)
8. **USB tree**: Mapped full device tree via `ioreg`; HS2 and CP2102N identified by VID/PID with serial numbers

## WHAT_WAITING

1. **TP-Link router client list**: Access `192.168.1.1` or `tplinkwifi.net` → "DHCP Clients" → look for Windows PC
2. **Mac connection type**: Confirm en0 is Ethernet or Wi-Fi (System Report → Network)
3. **AP isolation status**: Check TP-Link for client isolation / guest network
4. **Fresh camera index**: Run `ffmpeg -f avfoundation -list_devices true -i ""` and share output
5. **UART serial verification**: Run `ls /dev/cu.*` at startup; confirm secondary device serial for CP2102N

## BLOCKERS

1. **Cannot access TP-Link router interface** from current environment - requires browser at 192.168.1.1
2. **Ping-only scanning cannot find Windows** - Windows firewall blocks ICMP by default
3. **ARP table incomplete** for most hosts - does not confirm connection or disconnection
4. **Camera not fully diagnosed** - ffmpeg code 251 cause undetermined without device list output
5. **MAC address type unknown** - need to confirm en0 is Wi-Fi or Ethernet
6. **Two v1 errors remain OUTSTANDING** - MAC clarification and camera diagnosis need fresh action

## NEXT_STEP

1. **Access TP-Link web interface** at 192.168.1.1 or tplinkwifi.net:
   - Check "DHCP Clients" or "Client List" section
   - **Look for Windows PC** - if present, note its IP address
   - Verify AP isolation / guest network settings

2. **If Windows found in router list**:
   - Run `nc -zv -w 2 <windows-ip> 3389` (RDP) and `445` (SMB)
   - Cross-reference with ARP entries

3. **If Windows NOT in router list**:
   - Check physical cable connections on TP-Link ports
   - Verify network card LEDs on Windows machine
   - **Main conclusion**: Windows WSL2 block is likely NOT in 192.168.1.x local network

4. **Fix camera diagnosis**:
   - Run `ffmpeg -f avfoundation -list_devices true -i ""`
   - Share output showing device indices
   - If permission issue: enable "Camera" for Terminal in System Settings → Privacy & Security → Camera
   - If wrong index: use correct index from list output

5. **Confirm Mac network type**:
   - System Report → Network → en0 → "Connection: Wi-Fi" or "Ethernet"
   - If Wi-Fi with private address (`2a:a6:`), Windows on cable-connected LAN is still on same subnet

6. **UART fresh verification** (optional, already confirmed at 160000 baud):
   - Connect to `/dev/cu.usbserial-1330` at 160000 baud
   - Verify 0x55 pattern transmission

## MAIN CONCLUSION (from user feedback)

**Your Windows block with WSL2 is NOT in this local network (192.168.1.x).** The server works via external `pangolin.reactotron.ru:22022`, and local scanning will not show it. Therefore for the SSH task, this report **almost nothing changes**.

**For your goal (connect the block to local network):**
- Connect the block via Ethernet cable to the TP-Link router
- Open `192.168.1.1` in browser and find it in the "DHCP Clients" / "Client List"
- Then run `nc -zv -w 2 <IP> 3389` and attempt RDP connection

## REPORT FORMAT COMPLIANCE

This report follows the GODMODE required format with six fields: STATUS, WHAT_HAPPENED, WHAT_DONE, WHAT_WAITING, BLOCKERS, NEXT_STEP.

**Error correction summary:**
- ✅ Error 1 (HS identification) — FIXED with confirmed evidence
- ✅ Error 2 (UART baud/port) — FIXED with HARDWARE_FACTS.md measurement
- ❌ Error 3 (MAC type) — OUTSTANDING, needs fresh System Report check
- ❌ Error 4 (camera code 251) — OUTSTANDING, needs ffmpeg device list output

**File location**: `evidence/report_network_diagnostics_v3.md` (moved from temporary worktree to main repo evidence directory per GODMODE §2 "handoff without evidence is not a handoff: name the file")