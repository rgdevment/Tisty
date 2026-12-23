# do.sh js '<codigo>' | file <txt> | mat <material> | wall <nombre> | shot <nombre> | click x y | keys ... | sh '<orden>'
cd "$(dirname "$0")"; vm=${VM:?}; a=$1; shift; IN="/Volumes/My Shared Files/in"
case $a in
 js) printf '%s' "$1" > in/js.txt; tart exec $vm bash "$IN/js.sh";;
 file) cp "in/$1" in/js.txt; tart exec $vm bash "$IN/js.sh";;
 mat) tart exec $vm bash -c "echo $1 > ~/look-probe/material"; sleep .6;;
 wall) tart exec $vm bash -c "~/wall ~/$1.png"; sleep 1.2;;
 shot) python3 -I vnc.py run.log shot out/$1.png;;
 sh) tart exec $vm bash -c "$1";;
 *) python3 -I vnc.py run.log $a "$@";;
esac
