# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/), and this project adheres to
[Semantic Versioning](https://semver.org/).

## [0.1.0] - Unreleased

Initial release. A faithful, synchronous Rust port of the Python
[`pyzk`](https://github.com/fananimi/pyzk) library.

### Added
- `Zk` device client with a builder API and both TCP and UDP transports.
- Connection & authentication (`connect`, `disconnect`, comm-key auth).
- Device info: firmware/serial/platform/MAC/device-name/face & fingerprint
  versions, network params, PIN width, capacities (`read_sizes`).
- Device control: get/set time, restart, power off, refresh, free data, test
  voice, unlock door, lock state, write/clear LCD, register events.
- User management: list, create/update, delete, clear all data.
- Fingerprint templates: list, fetch one, save (high-rate), delete, enroll.
- Attendance: read all records, clear records.
- Live capture of attendance punches as an iterator with a stop handle.
- Offline unit tests for the wire protocol (checksum, comm-key, time codec,
  user/attendance (de)serialization).
