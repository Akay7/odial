# Design

## Context

The question for a new app already has a field for the name, and the file has `name` for it. What is missing is a good suggestion and a way to change it later.

## Goals / Non-Goals

**Goals:** a name that says which app it is, and that can be changed.

**Non-Goals:** finding more programs in the Start menu. Renaming the entry for all other apps.

## Decisions

### 1. The suggestion comes from the title

Most programs put their name at one end of the title, behind a dash. The part that has the name of the program's file as a whole word is taken, from the end. This is a rule about texts only, works on both systems and can be tested without windows.

Windows also knows a description of each program file, which is "Blender" here. But many games have that of their engine there, such as "BootstrapPackagedGame", while their title is right. And it would be one more thing to read from a program of somebody else.

Only a version with a point, or with a "v", is cut off, and only from a part that has the name of the program. So "Doom 3" keeps its number.

The same rule goes for the names of installed programs. It is applied after several versions of a program were joined, and not where two programs would then have the same name.

### 2. An app stays the same with another name

The settings compare an app with the file by what it is recognised by, `match` and `title`, and no longer by its name as well. Otherwise a renamed app would be one that was removed and another one that is new. Entries that are equal, also in their names, belong together first, and only the rest is compared without them. That tells apart several entries for the same windows, and entries of a later version with neither `match` nor `title`.

If the file has no `name`, and the user enters what is shown without one, none is written.

### 3. The page of a group does it

A group is renamed on a page with one field. An app gets the same page, with a sentence of its own below the buttons, because the dial does not show this name.

### 4. A name stands alone

"The menu for (Unsaved) — Blender 5.3.1" did not show where the name begins and what odial says about it. So the title is the name, and the rest is a comment with the look that all hints have already. The bar at the bottom stays as it is: "Not saved: Blender" has the comment first and a colon between.

Three buttons and a name do not fit beside each other in the smallest window. There, the buttons are below the name.

## Risks / Trade-offs

- [Two entries with the same `match` and `title` are told apart by their order only if their names changed] → odial never uses the second one.
