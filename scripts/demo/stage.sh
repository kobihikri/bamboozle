#!/bin/sh
# Put the recorder machine back on its staged state and hand it the take
# scripts. Runs on the Mac. Every take starts from here.
#   sh scripts/demo/stage.sh
set -eu
cd "$(dirname "$0")"
VM="$HOME/.claude/skills/bigone-vmware/vm.sh"
VMX='F:\VMs\recorder\recorder.vmx'
SNAPSHOT=stage

"$VM" vmrun revertToSnapshot "$VMX" "$SNAPSHOT"
"$VM" start "$VMX"

# The guest answers on a new or the same address; ask VMware which.
address() { "$VM" ip "$VMX" | tr -d '\r' | grep -E -o '([0-9]+\.){3}[0-9]+'; }
until GUEST=$(address) && ssh -o ConnectTimeout=5 -J bigone "demo@$GUEST" true < /dev/null; do
  sleep 2
done

# The guest's clock stopped at the snapshot; the vendor's site needs it right.
ssh -J bigone "demo@$GUEST" "sudo date -s @$(date +%s)" < /dev/null
scp -q -J bigone lib.sh take-fast.sh take-tedious.sh edit.sh "demo@$GUEST:takes/"
echo "staged: $GUEST"
