## Pattern 1

### interval+b

Op(b, [x, y]) if [x, y] < a

split interval:
-> [-?, a), [a,?]

if op b [x, y] = [?, a)
-> [?, a-1) - b = [x, y])
-> [?-b, min(y, a-b )) = [x, y]

-> [x-b , min(y, a-b))

if op b [x, y] = [a, ?)
-> [a, ?) = [x, y]
= [a, ?)= [x, y]
= [a, ?-b)= [x, y]
-> [max(x, a), y)

### b-interval

b - [x, y]) if [x, y] < a

split interval: [-?, a), [a,?]

-> b - [?, a) = [x, y]
-> [b-? b-a) = [x, y]
-> [b-x, min(b-a, y)]

b - [a, ?] = [x, y]
-> [max(a,]
