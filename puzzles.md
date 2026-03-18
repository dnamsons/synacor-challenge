Solutions to the lil puzzles we find inside the lil game

## ruins

_ + _ * _^2 + _^3 - _ = 399

red - 2
corroded - triangle
shiny - pentagon
concave - 7
blue - 9

### solve

```ruby
red = 2
corroded = 3
shiny = 5
concave = 7
blue = 9

def apply_ops(a,b,c,d,e) = a + b * (c ** 2) + (d ** 3) - e

coins = [red, corroded, shiny, concave, blue]

coins.permutation.find { |perm| apply_ops(*perm) == 399 }
```

### answer

blue, red, shiny, concave, corroded

## Vault

```
*  8  -  1  v
4  *  11 *
+  4  -  18
o  -  9  *
```

o = 22
v = 30


### Brute forced manual solution by observing the properties of the puzzle
((22 + 4 - 11) * 4) - 18 - 11 - 1


