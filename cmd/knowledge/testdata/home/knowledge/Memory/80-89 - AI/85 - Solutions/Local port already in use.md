---
type: solution
status: validated
date: 2026-01-12
tools: [syncthing, windows]
---
## Problem

A service cannot open its port on Windows.

## Solution

Find the process that owns it: `Get-NetTCPConnection -LocalPort 8384 -State Listen`.
