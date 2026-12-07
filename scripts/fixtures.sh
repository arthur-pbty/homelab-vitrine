#!/bin/sh
# Enregistre des réponses réelles de l'API Proxmox (lecture seule), réduites aux champs utilisés :
# pas de nom d'invité, de version, de numéro de série ni d'adresse.
set -eu
dir="$(dirname "$0")/../tests/fixtures"
ssh root@pve0 "pvesh get /nodes/pve0/status --output-format json" | python3 -c '
import sys, json
d = json.load(sys.stdin)
print(json.dumps({"data": {"cpu": d["cpu"], "uptime": d["uptime"],
  "memory": {"total": d["memory"]["total"], "used": d["memory"]["used"]},
  "cpuinfo": {"cpus": d["cpuinfo"]["cpus"], "cores": d["cpuinfo"]["cores"]}}}, indent=1))' > "$dir/pve_status.json"
for t in lxc qemu; do
  ssh root@pve0 "pvesh get /nodes/pve0/$t --output-format json" | python3 -c '
import sys, json
d = json.load(sys.stdin)
print(json.dumps({"data": [{k: x.get(k) for k in ("vmid", "status", "uptime", "type") if k in x} for x in sorted(d, key=lambda x: x["vmid"])]}, indent=1))' > "$dir/pve_$t.json"
done
