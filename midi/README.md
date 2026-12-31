# MIDI 2.0 profile: Long-Delay.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/racks/dly-Nk-read-N/source` | text |
| `inputs/racks/dly-Nk-read-N/state` | enum |
| `inputs/racks/dly-Nk-read-N/level_db` | number |
| `inputs/racks/mN-read-N/source` | text |
| `inputs/racks/mN-read-N/state` | enum |
| `inputs/racks/mN-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `racks/dly-1k/insert` | bool |
| `racks/dly-1k/ms` | number |
| `racks/dly-1k/on` | bool |
| `racks/dly-1k/out_db` | number |
| `racks/dly-1k/out_drive` | number |
| `racks/dly-1k/pre_drive` | number |
| `racks/dly-1k/pre_gain_db` | number |
| `racks/m423/cover` | bool |
| `racks/m423/dump` | bool |
| `racks/m423/feet` | number |
| `racks/m423/insert` | bool |
| `racks/m423/level1_db` | number |
| `racks/m423/level2_db` | number |
| `racks/m423/level3_db` | number |
| `racks/m423/level4_db` | number |
| `racks/m423/level_db` | number |
| `racks/m423/metres` | number |
| `racks/m423/ms` | number |
| `racks/m423/ms1` | number |
| `racks/m423/ms2` | number |
| `racks/m423/ms3` | number |
| `racks/m423/ms4` | number |
| `racks/m423/on` | bool |
| `racks/m423/out_db` | number |
| `racks/m423/out_drive` | number |
| `racks/m423/pre_drive` | number |
| `racks/m423/pre_gain_db` | number |
| `racks/m423/rebuild` | bool |
| `racks/m423/samples` | number |
| `racks/m423/sel` | number |
| `racks/m423/temp_c` | number |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
