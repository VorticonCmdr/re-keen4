# Game files

The copy studied is described by its `file_id.diz` as:

> Commander Keen in Goodbye, Galaxy! Episode IV: Secret of the Oracle, v1.4 EGA (1993), GT Software

| File           | Contents                                             |
|----------------|------------------------------------------------------|
| `KEEN4.EXE`    | Game executable (LZEXE-packed, see [exe-analysis](exe-analysis.md)) |
| `EGAGRAPH.CK4` | EGA graphics (Huffman-compressed chunks)             |
| `GAMEMAPS.CK4` | Level maps                                           |
| `AUDIO.CK4`    | Sound effects and music                              |

The graphics, map and audio headers that index the `.CK4` files are not in separate
files. They are linked into `KEEN4.EXE` as far data, and the two Huffman dictionaries
sit in DGROUP. Locations are in [binary-map](binary-map.md#far-data-1f2102f350).

## Identifying the executable

| Property  | Value                                                              |
|-----------|--------------------------------------------------------------------|
| Size      | 106,178 bytes                                                      |
| File date | 1993-07-19                                                         |
| MD5       | `408835cc780f881183c7d4f6c0a97a86`                                 |
| SHA-256   | `2e4617f10ffe33d82479ac4704a5eec4453cfdf0afe4d8ab0e3f75f63a756c43` |
