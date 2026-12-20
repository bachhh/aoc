## Pattern 1

### interval+b

```
acc + b if acc < a result: [x, y], find the interval acc

-> split into 2 pre-image intervals [-?, a), [a,?], the image is [x, y]

left side [?, a)
-> [?, a-1] + b = [x, y]
-> [x-b , min(y-b, a-1)]

right side
-> [a, ?] + b = [x, y]
->[a, ?-b]= [x, y]
-> [max(x, a), y]
```

### b-interval

```
b - [x, y]) if [x, y] < a

split interval: [-?, a-1], [a,?]

-> b - [?, a-1] = [x, y]
-> [b-?, a-1] = [x, y]
-> [b-x, min(a-1, b-y)]

[a, ?] = [x, y]
-> [max(a, x), y]
```

```
acc+b if acc > a
split: [-?, a], [a+1, +?]

[-?,a] = [x,y]
-> = [x, min(a, y)]

[a+1, ?] +b = [x, y]
 -> = [min(a+1, x-b), y-b]


b - acc if acc > a
split: [-?, a], [a+1, +?]

[-?,a] = [x,y]
-> = [x, min(a, y)]

b - [a+1, ?] = [x, y]
 -> = [min(a+1, b-x), b-y]
```
