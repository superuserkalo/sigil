---
slug: server-hosting
title: Host a Deadlock server: server.cfg and start line for Deadworks | Sigil
description: Host your own Deadlock server with Deadworks on Windows or with Docker. Build its server.cfg and start line in your browser, or let Sigil's Host tab run it.
h1: Host a Deadlock server
nav: Server hosting
line: A Deadworks server: server.cfg and start line
group: Tools
related: deadlock-config, launch, faq
kind: server
published: 2026-12-21
updated: 2026-12-21
---
Host a Deadlock server with Deadworks, on Windows or with Docker. Sigil's Host tab sets it up and runs it for you; or build its `server.cfg` and start line here and run it yourself.

## Where the files go

- `server.cfg`: the Deadworks server's `game/citadel/cfg/` folder, or `./configs/` beside Docker's `compose.yaml`.
- `.env`: beside Docker's `compose.yaml`.

## Questions

### What is Deadworks?

A tool that runs Deadlock's own dedicated server outside Valve's matchmaking, so friends can join your address and port. See [deadworks.net](https://deadworks.net).

### What does Sigil's Host tab do?

It sets up a Deadworks server on your Windows PC, starts and stops it, and shows its console.

### Is the remote console on?

Only when you turn it on. Then it gets a 24 character random password from your browser's own generator.
