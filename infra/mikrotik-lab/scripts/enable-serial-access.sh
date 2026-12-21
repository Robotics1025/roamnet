#!/usr/bin/env bash
# Grant the lab user access to host serial devices (dialout group).
# Requires sudo password once; re-login (or reboot) for the new group to apply.
set -euo pipefail
sudo usermod -aG dialout robotics1025
echo "Added robotics1025 to dialout. Log out and back in (or reboot) before serial reads work."
