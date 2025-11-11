# jumpNlang
A small esoteric programming language inspired by Jump ’n’ Run games

## idea
The code is structured like a 2D jump ’n’ Run game. Variables can be picked up by a process. There are operators to interact with these variables.
Each process has one main variable called hand. Other variables are stored in an array called backpack. There is a pointer for the current backpack item. The hand item can interact with the current item in the backpack. Items are always numbers.

## operators
```
! => spawns a new process. Moves to the right by default 
= => ground. A process needs a ground beneath or else it moves down.
> => The process will go right in the future
< => The process will go left in the future
) => Move the pointer on the backpack to the next item
( => Move the pointer on the backpack to the last item
~ => Drop the current hand item into an itembox
| => End process
^ => Jump up to the next ground
. => Print item as number
: => Print item as ascii
, => Input from the command line
$ => Add item to the end of the backpack
+ => Add hand item to current backpack item
- => Subtract hand item from current backpack item
* => Multiple hand item with current backpack item
/ => Divide hand item from current backpack item
% => Modulo hand item from current backpack item
[] => itembox. You can store a number in it
```
