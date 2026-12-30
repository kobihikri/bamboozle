# The guided screen, state by state

Printed by `sh scripts/check-gallery.sh --write` from the code that draws the
screen, and held equal to it by `sh scripts/check-gallery.sh`. The data is
made up; nothing here was fetched or written. Each state is shown at 80 by
24 and at 60 by 16, the smallest window the screen is laid out in; the
states that name the vendor are shown once more for eSUN.

## Starting

### Polymaker, 80 by 24

```text
  bamboozle                                                      Look · 1 of 4

  Let me look around...

  I will contact:
    wiki.polymaker.com
  These are Polymaker's own files, from Polymaker's own site.

  ● Found Bambu Studio and 1 printer   4 kB   18 ms
  ● Fetched the vendor's catalogue   412 kB   380 ms
  ● Added the first filament, 0.4 nozzle   2 kB   12 ms











  ────────────────────────────────────────────────────────────────────────────
                                                                        q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                      Look · 1 of 4

Let me look around...

I will contact:
  wiki.polymaker.com
These are Polymaker's own files, from Polymaker's own site.

● Found Bambu Studio and 1 printer   4 kB   18 ms
● Fetched the vendor's catalogue   412 kB   380 ms
● Added the first filament, 0.4 nozzle   2 kB   12 ms



────────────────────────────────────────────────────────────
                                                      q quit
```

## Looking

### Polymaker, 80 by 24

```text
  bamboozle                                                      Look · 1 of 4

  Let me look around...

  I will contact:
    wiki.polymaker.com
  These are Polymaker's own files, from Polymaker's own site.

  ● Found Bambu Studio and 1 printer   4 kB   18 ms
  ● Fetched the vendor's catalogue   412 kB   380 ms
  ● Added the first filament, 0.4 nozzle   2 kB   12 ms











  ────────────────────────────────────────────────────────────────────────────
                                                                        q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                      Look · 1 of 4

Let me look around...

I will contact:
  wiki.polymaker.com
These are Polymaker's own files, from Polymaker's own site.

● Found Bambu Studio and 1 printer   4 kB   18 ms
● Fetched the vendor's catalogue   412 kB   380 ms
● Added the first filament, 0.4 nozzle   2 kB   12 ms



────────────────────────────────────────────────────────────
                                                      q quit
```

### eSUN, 80 by 24

```text
  bamboozle                                                      Look · 1 of 4

  Let me look around...

  I will contact:
    www.esun3d.com
  These are eSUN's own files, from eSUN's own site.

  ● Found Bambu Studio and 1 printer   4 kB   18 ms
  ● Fetched the vendor's catalogue   412 kB   380 ms
  ● Added the first filament, 0.4 nozzle   2 kB   12 ms











  ────────────────────────────────────────────────────────────────────────────
                                                                        q quit
```

## Choosing

### Polymaker, 80 by 24

```text
  bamboozle                                                    Choose · 2 of 4

  Which Polymaker filaments do you want on your Bambu Lab H2C?

    PLA                                                                 1 of 2
  › ■ PolyLite PLA                □ 0.2  ■ 0.4  □ 0.6  □ 0.8
    □ PolyTerra PLA
    PETG                                                                1 of 1
    ■ PolyLite PETG               □ 0.2  ■ 0.4  □ 0.6  □ 0.8













  ────────────────────────────────────────────────────────────────────────────
  2 to add · 1 to remove              space tick  enter review  / find  ? keys
```

### Polymaker, 60 by 16

```text
bamboozle                                    Choose · 2 of 4

Which Polymaker filaments do you want on your Bambu Lab H2C?

  PLA                                                 1 of 2
› ■ PolyLite PLA                ■ 0.4
  □ PolyTerra PLA
  PETG                                                1 of 1
  ■ PolyLite PETG               ■ 0.4





────────────────────────────────────────────────────────────
                    space tick  enter review  / find  ? keys
```

### eSUN, 80 by 24

```text
  bamboozle                                                    Choose · 2 of 4

  Which eSUN filaments do you want on your Bambu Lab H2C?

    PLA and PLA+                                                        1 of 2
  › ■ PLA+                        □ 0.2  ■ 0.4  □ 0.6  □ 0.8
    □ ePLA-Matte
    PETG and ABS                                                        1 of 1
    ■ ABS+                        □ 0.2  ■ 0.4  □ 0.6  □ 0.8













  ────────────────────────────────────────────────────────────────────────────
  2 to add · 1 to remove              space tick  enter review  / find  ? keys
```

## Reviewing

### Polymaker, 80 by 24

```text
  bamboozle                                                    Review · 3 of 4

  Here is what I will do.

  In ~/Library/Application Support/BambuStudio/user/default

  + Polymaker PolyLite PLA @Bambu Lab H2C 0.4 nozzle
  + Polymaker PolyLite PETG @Bambu Lab H2C 0.4 nozzle
  − Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle

  Nothing else in Bambu Studio is touched.











  ────────────────────────────────────────────────────────────────────────────
  2 to add · 1 to remove                      enter go ahead  esc back  q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                    Review · 3 of 4

Here is what I will do.

In ~/Library/Application Support/BambuStudio/user/default

+ Polymaker PolyLite PLA @Bambu Lab H2C 0.4 nozzle
+ Polymaker PolyLite PETG @Bambu Lab H2C 0.4 nozzle
− Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle

Nothing else in Bambu Studio is touched.



────────────────────────────────────────────────────────────
                            enter go ahead  esc back  q quit
```

### eSUN, 80 by 24

```text
  bamboozle                                                    Review · 3 of 4

  Here is what I will do.

  In ~/Library/Application Support/BambuStudio/user/default

  + eSUN PLA+ @Bambu Lab H2C 0.4 nozzle
  + eSUN ABS+ @Bambu Lab H2C 0.4 nozzle
  − eSUN ePLA-Matte @Bambu Lab H2C 0.4 nozzle

  Nothing else in Bambu Studio is touched.











  ────────────────────────────────────────────────────────────────────────────
  2 to add · 1 to remove                      enter go ahead  esc back  q quit
```

## WaitingForStudio

### Polymaker, 80 by 24

```text
  bamboozle                                                    Review · 3 of 4

  Please close Bambu Studio and I will carry on.

  I am checking again every few seconds.

















  ────────────────────────────────────────────────────────────────────────────
                                                              esc back  q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                    Review · 3 of 4

Please close Bambu Studio and I will carry on.

I am checking again every few seconds.









────────────────────────────────────────────────────────────
                                            esc back  q quit
```

## Applying

### Polymaker, 80 by 24

```text
  bamboozle                                                     Apply · 4 of 4

  Updating Bambu Studio. You can leave this running.

  ██████████████████████████████  3 of 3

  Found Bambu Studio and 1 printer                               4096 B  18 ms
  Fetched the vendor's catalogue                              412000 B  380 ms
  Added the first filament, 0.4 nozzle                           2048 B  12 ms













  ────────────────────────────────────────────────────────────────────────────
  Nothing is lost if you stop now.                         d details  esc stop
```

### Polymaker, 60 by 16

```text
bamboozle                                     Apply · 4 of 4

Updating Bambu Studio. You can leave this running.

██████████████████████████████  3 of 3

Found Bambu Studio and 1 printer               4096 B  18 ms
Fetched the vendor's catalogue              412000 B  380 ms
Added the first filament, 0.4 nozzle           2048 B  12 ms





────────────────────────────────────────────────────────────
                                         d details  esc stop
```

## Verifying

### Polymaker, 80 by 24

```text
  bamboozle                                                     Apply · 4 of 4

  Checking the result.

  ██████████████████████████████  3 of 3

  Found Bambu Studio and 1 printer                               4096 B  18 ms
  Fetched the vendor's catalogue                              412000 B  380 ms
  Added the first filament, 0.4 nozzle                           2048 B  12 ms













  ────────────────────────────────────────────────────────────────────────────
                                                                     d details
```

### Polymaker, 60 by 16

```text
bamboozle                                     Apply · 4 of 4

Checking the result.

██████████████████████████████  3 of 3

Found Bambu Studio and 1 printer               4096 B  18 ms
Fetched the vendor's catalogue              412000 B  380 ms
Added the first filament, 0.4 nozzle           2048 B  12 ms





────────────────────────────────────────────────────────────
                                                   d details
```

## Done

### Polymaker, 80 by 24

```text
  bamboozle                                                             Result

  Done.

  3 planned · 3 done · 0 failed
  418144 B in 410 ms

  Audit: ~/.bamboozle/audit/latest.jsonl














  ────────────────────────────────────────────────────────────────────────────
                                                             d details  q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                             Result

Done.

3 planned · 3 done · 0 failed
418144 B in 410 ms

Audit: ~/.bamboozle/audit/latest.jsonl






────────────────────────────────────────────────────────────
                                           d details  q quit
```

## PartlyDone

### Polymaker, 80 by 24

```text
  bamboozle                                                             Result

  Some things did not work.

  3 planned · 2 done · 1 failed
  418144 B in 410 ms

  × Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle: Bambu Studio's folder
  is read-only
  Audit: ~/.bamboozle/audit/latest.jsonl












  ────────────────────────────────────────────────────────────────────────────
                                                    r retry  d details  q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                             Result

Some things did not work.

3 planned · 2 done · 1 failed
418144 B in 410 ms

× Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle: Bambu
Studio's folder is read-only
Audit: ~/.bamboozle/audit/latest.jsonl




────────────────────────────────────────────────────────────
                                  r retry  d details  q quit
```

## Failed

### Polymaker, 80 by 24

```text
  bamboozle                                                             Result

  I could not get started.

  3 planned · 2 done · 1 failed
  418144 B in 410 ms

  × Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle: Bambu Studio's folder
  is read-only
  Audit: ~/.bamboozle/audit/latest.jsonl












  ────────────────────────────────────────────────────────────────────────────
                                                               r retry  q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                             Result

I could not get started.

3 planned · 2 done · 1 failed
418144 B in 410 ms

× Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle: Bambu
Studio's folder is read-only
Audit: ~/.bamboozle/audit/latest.jsonl




────────────────────────────────────────────────────────────
                                             r retry  q quit
```

## Left

### Polymaker, 80 by 24

```text
  bamboozle                                                             Result

  Nothing was changed.

  3 planned · 3 done · 0 failed
  418144 B in 410 ms

  Audit: ~/.bamboozle/audit/latest.jsonl














  ────────────────────────────────────────────────────────────────────────────
                                                                        q quit
```

### Polymaker, 60 by 16

```text
bamboozle                                             Result

Nothing was changed.

3 planned · 3 done · 0 failed
418144 B in 410 ms

Audit: ~/.bamboozle/audit/latest.jsonl






────────────────────────────────────────────────────────────
                                                      q quit
```
