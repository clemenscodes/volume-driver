load fs0:\volume_driver_x64.efi
load fs0:\ext2_x64.efi
map -r
for %a in fs1 fs2
  if exist %a:\volume.txt then
    type %a:\volume.txt
    %a:\EFI\shell.efi -nomap -noversion -nostartup -exit echo volume-driver: image of the logical volume started
  endif
  if exist %a:\root.txt then
    type %a:\root.txt
  endif
endfor
reconnect -r
map -r
for %a in fs1 fs2
  if exist %a:\volume.txt then
    type %a:\volume.txt
  endif
  if exist %a:\root.txt then
    type %a:\root.txt
  endif
endfor
reset -s
