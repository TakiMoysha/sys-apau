# System Widgets Helper

Inspired by conky, i3status and randy.

- `uname` - info about system
- `uptime` - just uptime of system

- `anomaly` - high cpu/io-read/io-write performance (`iostat -xh 2`)



## Benches

Scaling gov to `performance` and pinning the run to a particular CPU with `taskset`.

```bash
cargo bench --norun # build with all cpu
taskset 0x4 cargo bench # pin bench to CPU 0x4
```

## TODO

- [ ] PKGBUILD
- [ ] git-cliff or changelog
