<p align="center">
  <img width="300" src="https://user-images.githubusercontent.com/515948/183092470-ec73510b-ba81-41ad-af69-5ffea6fe68ab.png" alt="epo logo" />
</p>

<p align="center">
  <a href="https://github.com/wtetsu/epo/actions/workflows/test.yml"><img src="https://github.com/wtetsu/epo/actions/workflows/test.yml/badge.svg" alt="Test" /></a>
  <a href="https://codecov.io/gh/wtetsu/epo"><img src="https://codecov.io/gh/wtetsu/epo/branch/master/graph/badge.svg?token=26lMbyfI60" alt="codecov" /></a>
</p>

# epo

Handy epoch converter.

- 📆 Epoch to Date
- ⏳ Date to Epoch
- 💻 JavaScript Support
- 📑 Markdown Output
- 🌎 Multi-Timezone
- 🌐 Flexible Timezone Input (e.g., +0900, Asia/Tokyo, GMT, new_york)
- ⏰ Daylight Saving Awareness

```bash
$ epo 1797071400 -0500 +0900
|      Epoch |                    -0500 |                    +0900 |
| ---------- | ------------------------ | ------------------------ |
| 1797071400 | 2026-12-12T05:30:00-0500 | 2026-12-12T19:30:00+0900 |
```



# Installation

## Brew (for macOS)

```
brew tap wtetsu/epo https://github.com/wtetsu/epo
brew install epo
```

If you tapped the former `wtetsu/homebrew-epo` repository, point the tap to this repository:

```
brew tap --custom-remote wtetsu/epo https://github.com/wtetsu/epo
```

## Download binary

https://github.com/wtetsu/epo/releases

## From source code

```
cargo install epo
```

# Examples

## Epoch -> Date

```bash
$ epo 1796083200 1796083200+86400 "1796083200+86400*2" los_angeles greenwich tokyo

|      Epoch |      America/Los_Angeles |                Greenwich |               Asia/Tokyo |
| ---------- | ------------------------ | ------------------------ | ------------------------ |
| 1796083200 | 2026-11-30T16:00:00-0800 | 2026-12-01T00:00:00+0000 | 2026-12-01T09:00:00+0900 |
| 1796169600 | 2026-12-01T16:00:00-0800 | 2026-12-02T00:00:00+0000 | 2026-12-02T09:00:00+0900 |
| 1796256000 | 2026-12-02T16:00:00-0800 | 2026-12-03T00:00:00+0000 | 2026-12-03T09:00:00+0900 |
```

<details>
  <summary>Other examples</summary>

```bash
$ epo 0

| Epoch |               Asia/Tokyo |
| ----- | ------------------------ |
|     0 | 1970-01-01T09:00:00+0900 |
```

```bash
$ epo 0 +9 +1 -5

| Epoch |                    +0900 |                    +0100 |                    -0500 |
| ----- | ------------------------ | ------------------------ | ------------------------ |
|     0 | 1970-01-01T09:00:00+0900 | 1970-01-01T01:00:00+0100 | 1969-12-31T19:00:00-0500 |
```

```bash
$ epo 0 tokyo london new_york

| Epoch |               Asia/Tokyo |            Europe/London |         America/New_York |
| ----- | ------------------------ | ------------------------ | ------------------------ |
|     0 | 1970-01-01T09:00:00+0900 | 1970-01-01T01:00:00+0100 | 1969-12-31T19:00:00-0500 |
```

You can write JavaScript code.

```bash
$ epo 1797071400 1797071400+86400 1797071400-86400 london

|      Epoch |            Europe/London |
| ---------- | ------------------------ |
| 1797071400 | 2026-12-12T10:30:00+0000 |
| 1797157800 | 2026-12-13T10:30:00+0000 |
| 1796985000 | 2026-12-11T10:30:00+0000 |
```

```bash
$ epo "[now, now+86400, now+86400*2]" Monaco London Tokyo

|      Epoch |            Europe/Monaco |            Europe/London |               Asia/Tokyo |
| ---------- | ------------------------ | ------------------------ | ------------------------ |
| 1797060694 | 2026-12-12T08:31:34+0100 | 2026-12-12T07:31:34+0000 | 2026-12-12T16:31:34+0900 |
| 1797147094 | 2026-12-13T08:31:34+0100 | 2026-12-13T07:31:34+0000 | 2026-12-13T16:31:34+0900 |
| 1797233494 | 2026-12-14T08:31:34+0100 | 2026-12-14T07:31:34+0000 | 2026-12-14T16:31:34+0900 |
```

```bash
$ epo "range(100).map(a=>now+86400*a)" Monaco London Tokyo

|      Epoch |            Europe/Monaco |            Europe/London |               Asia/Tokyo |
| ---------- | ------------------------ | ------------------------ | ------------------------ |
| 1797060694 | 2026-12-12T08:31:34+0100 | 2026-12-12T07:31:34+0000 | 2026-12-12T16:31:34+0900 |
| 1797147094 | 2026-12-13T08:31:34+0100 | 2026-12-13T07:31:34+0000 | 2026-12-13T16:31:34+0900 |
...
| 1805527894 | 2027-03-20T08:31:34+0100 | 2027-03-20T07:31:34+0000 | 2027-03-20T16:31:34+0900 |
| 1805614294 | 2027-03-21T08:31:34+0100 | 2027-03-21T07:31:34+0000 | 2027-03-21T16:31:34+0900 |
```

</details>

## Date -> Epoch

```bash
$ epo 2026-12-01T00:00:00 2026-12-02T00:00:00 2026-12-03T00:00:00 los_angeles greenwich tokyo

|                Date | America/Los_Angeles |  Greenwich | Asia/Tokyo |
| ------------------- | ------------------- | ---------- | ---------- |
| 2026-12-01T00:00:00 |          1796112000 | 1796083200 | 1796050800 |
| 2026-12-02T00:00:00 |          1796198400 | 1796169600 | 1796137200 |
| 2026-12-03T00:00:00 |          1796284800 | 1796256000 | 1796223600 |
```

## Advanced

You can also write JavaScript code (`range` returns an array).

```javascript
epo "range(10).map(i=>1772963700+i*60)" los_angeles phoenix
```

epo prints a Markdown formatted table, so it can be pasted as is.

|      Epoch |      America/Los_Angeles |          America/Phoenix |
| ---------- | ------------------------ | ------------------------ |
| 1772963700 | 2026-03-08T01:55:00-0800 | 2026-03-08T02:55:00-0700 |
| 1772963760 | 2026-03-08T01:56:00-0800 | 2026-03-08T02:56:00-0700 |
| 1772963820 | 2026-03-08T01:57:00-0800 | 2026-03-08T02:57:00-0700 |
| 1772963880 | 2026-03-08T01:58:00-0800 | 2026-03-08T02:58:00-0700 |
| 1772963940 | 2026-03-08T01:59:00-0800 | 2026-03-08T02:59:00-0700 |
| 1772964000 | 2026-03-08T03:00:00-0700 | 2026-03-08T03:00:00-0700 |
| 1772964060 | 2026-03-08T03:01:00-0700 | 2026-03-08T03:01:00-0700 |
| 1772964120 | 2026-03-08T03:02:00-0700 | 2026-03-08T03:02:00-0700 |
| 1772964180 | 2026-03-08T03:03:00-0700 | 2026-03-08T03:03:00-0700 |
| 1772964240 | 2026-03-08T03:04:00-0700 | 2026-03-08T03:04:00-0700 |

In the above table, you can see the moment when Los Angeles enters daylight saving time: -0800 becomes -0700, and suddenly it is 03:00. Incidentally, Phoenix is known as an area in the U.S. where daylight saving time is not adopted, and it remains at -0700 all the time.


## License

epo is published under the MIT license.

## Third-party data

This project includes some third-party data:

### Great Rust libraries

- See [Cargo.toml](./Cargo.toml)
