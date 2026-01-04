#!/bin/sh

for f in $(ls txt | sort -n )
do
	echo
	echo
	echo $f
	echo
	echo print?
	read -n 1 answer
	#printf "%s" "$answer" | xxd
	if [ "$answer" = "y" ]
	then
		echo printing.
		cat "txt/$f" > /dev/usb/lp0
	else
		echo skipping.
	fi

done

