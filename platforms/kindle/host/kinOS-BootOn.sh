#!/bin/sh
# Name: kinOS: boot ON
# Author: kinOS
# Makes the Kindle show the kinOS boot menu at power-on (5 s countdown, defaults to kinOS).
FB=/mnt/us/libkh/bin/fbink
say() { [ -x "$FB" ] && "$FB" -q -y -6 -m "$*" >/dev/null 2>&1; }
if [ ! -f /mnt/us/kos/kinos.conf ] || [ ! -f /mnt/us/kos/kos-boot.sh ]; then
    say "kinOS boot files missing in kos/"; exit 1
fi
# install the hook first, then drop the ones from earlier names (Folio OS, Kindle Linux), so the
# boot menu never runs twice
mntroot rw && cp /mnt/us/kos/kinos.conf /etc/upstart/kinos.conf && rm -f /etc/upstart/folio.conf /etc/upstart/kindle-linux.conf; rc=$?
mntroot ro
rm -f /mnt/us/kos/boot-pending
if [ $rc -eq 0 ]; then say "Boot into kinOS: ON"; else say "Failed to enable boot (see kos.log)"; fi
