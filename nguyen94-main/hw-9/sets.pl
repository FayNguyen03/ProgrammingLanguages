%Define member rule 
isMember([X|_], Y):-
    X = Y.
isMember([_|XS], Y):-
    isMember(XS, Y).

%Define the length rule
theLength([], Y):-
    Y = 0.
theLength([_], Y):-
    Y = 1.
theLength([_|XS], Y):-
    theLength(XS,Z),
    Y is Z + 1.

%Removing all the repeated elements

removeRepeats([], []).

removeRepeats([X|XS], Removed):-
    isMember(XS, X),
    removeRepeats(XS, Removed).

removeRepeats([X|XS], [X|Removed]):-
    \+ isMember(XS, X),
    removeRepeats(XS, Removed).

%Keeping all the repeated elements

%Helper function
removeElement([],Z,[]).
removeElement([X|XS],Z,Y):-
    X == Z,
    removeElement(XS,Z,Y).
removeElement([X|XS],Z,[X|Y]):-
   \+ X == Y,
   removeElement(XS,Z,Y).

findRepeats([], []).

findRepeats([X|XS], [X|Remained]):-
    isMember(XS,X),
    removeElement(XS, X, Y),
    findRepeats(Y,Remained).

findRepeats([X|XS], Remained) :-
    \+ isMember(XS,X),
    findRepeats(XS, Remained).


%check a list is a set
set([]).

set(X):-
    removeRepeats(X,Y),
    X = Y.

union([], [], []).

union(X, Y, Z):-
%check whether the input is a set
    set(X),
    set(Y),
%concatenate X + Y
    append(X,Y,U),
    removeRepeats(U,V),
    Z=V.

intersection([],Y,[]).

intersection([X|XS], Y, [X|U]):-
    set([X|XS]),
    set(Y),
    isMember(Y,X),
    intersection(XS, Y, U).

intersection([X|XS], Y, U):-
    set([X|XS]),
    set(Y),
    \+ isMember(Y,X),
    intersection(XS, Y, U).

isDistinct(X, Y):-
    set(X),
    set(Y),
    \+ theLength(X) = theLength(Y).

isDistinct(X, Y):-
    set(X),
    set(Y),
    theLength(X) = theLength(Y),
    union(X,Y,Z),
    \+ Z = X.


isSame(X, Y):-
    set(X),
    set(Y),
    theLength(X) = theLength(Y),
    union(X,Y,Z),
    Z = X.
    




