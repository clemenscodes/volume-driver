{
  callPackage,
  driver,
  e2fsprogs,
  edk2-uefi-shell,
  gptfdisk,
  lvm2,
  mtools,
  OVMF,
  qemu_test,
  stdenv,
}:
let
  inherit (builtins) concatStringsSep;
  image_name = "volume_driver_x64.efi";
  image = "${driver}/lib/volume-driver/${image_name}";
  shell = "${edk2-uefi-shell}/shell.efi";
  efifs = callPackage ./efifs { };
  file_system_driver_name = "ext2_x64.efi";
  file_system_driver = "${efifs}/lib/efifs/${file_system_driver_name}";
  firmware = "${OVMF.fd}/FV/OVMF.fd";
  physical_volume_uuid = "Lw4vPhm1d0xN3dGkTq7yZ2cRb8sAe5Fu";
  partition_start = toString (9 * 1048576);
  partition_size = toString (61 * 1048576);
  text_offset = toString (1048576 - 4096 - 200);
  compilation = "cc -O2 -Wall -Wextra -Werror";
  metadata_dump = concatStringsSep " " [
    "${lvm2.bin}/bin/pvck"
    "--nolocking"
    "--config 'global { activation = 0 }'"
    "--dump metadata"
    "--file metadata.txt"
    "physical-volume.img"
  ];
  disk_guid = "6f3c1a52-8d47-4b9e-a1c2-5e7d9f0b3a64";
  system_partition_guid = "2b8e4d17-c3a9-4f61-9e05-7a1d6c8f2e93";
  volume_partition_guid = "d41a7c96-5e28-4b3f-8c07-9f6e2a1b5d38";
  volume_path =
    "VenMedia(BF9ADCD7-9CF2-4F67-974B-817EFEE36BB6,4E653872547A2D3462566"
    + "32D4873326D2D5177366B2D4C7039782D447933662D476137754A6F)";
  content = "volume-driver: content of the logical volume boot";
  root_content = "volume-driver: content of the logical volume root";
  start_message = "volume-driver: image of the logical volume started";
  count = "awk -f ${./foreign_code/count.awk}";
in
stdenv.mkDerivation {
  name = "end-to-end";
  dontUnpack = true;
  nativeBuildInputs = [
    e2fsprogs
    gptfdisk
    mtools
    qemu_test
  ];
  buildPhase = ''
    ${compilation} -o physical-volume ${./physical_volume.c}
    truncate --size=71M disk.img
    sgdisk --disk-guid=${disk_guid} \
      --new=1:2048:+8M --typecode=1:ef00 \
      --partition-guid=1:${system_partition_guid} \
      --new=2:18432:+61M --typecode=2:8e00 \
      --partition-guid=2:${volume_partition_guid} disk.img > /dev/null
    truncate --size=8M system.img
    mformat -i system.img -v ESP ::
    mmd -i system.img ::/EFI ::/EFI/BOOT
    mcopy -i system.img ${shell} ::/EFI/BOOT/BOOTX64.EFI
    mcopy -i system.img ${image} ::/${image_name}
    mcopy -i system.img ${file_system_driver} ::/${file_system_driver_name}
    mcopy -i system.img ${./foreign_code/startup.nsh} ::/startup.nsh
    truncate --size=36M volume.img
    mformat -i volume.img -F -c 1 -v BOOT ::
    truncate --size=21M filler.bin
    mcopy -i volume.img filler.bin ::/filler.bin
    mcopy -i volume.img ${./foreign_code/volume.txt} ::/volume.txt
    mmd -i volume.img ::/EFI
    mcopy -i volume.img ${shell} ::/EFI/shell.efi
    mkdir root
    cp ${./foreign_code/root.txt} root/root.txt
    mke2fs -q -t ext4 -d root -L root root.img 16M
    dd if=system.img of=disk.img bs=1M seek=1 conv=notrunc status=none
    dd if=root.img of=disk.img bs=1M seek=54 conv=notrunc status=none
    dd if=volume.img of=disk.img bs=1M count=20 seek=26 \
      conv=notrunc status=none
    dd if=volume.img of=disk.img bs=1M skip=20 count=16 seek=10 \
      conv=notrunc status=none
    ./physical-volume disk.img ${partition_start} ${partition_size} \
      ${physical_volume_uuid} ${./foreign_code/volume_group.txt} \
      ${text_offset}
    export LVM_SYSTEM_DIR="$PWD/lvm"
    mkdir lvm
    dd if=disk.img of=physical-volume.img bs=1M skip=9 count=61 status=none
    if ! ${metadata_dump} 2> metadata.log; then
      cat metadata.log
      echo "error: end-to-end: lvm2 refused the physical volume"
      exit 1
    fi
    if ! cmp metadata.txt ${./foreign_code/volume_group.txt}; then
      echo "error: end-to-end: lvm2 read another metadata text"
      exit 1
    fi
    echo "end-to-end: lvm2 read the metadata text"
    mkfifo serial.in serial.out
    start_time=$(date +%s%N)
    timeout 20 qemu-system-x86_64 -machine q35 -m 256 -nodefaults \
      -display none -bios ${firmware} \
      -drive file=disk.img,format=raw,if=virtio \
      -chardev pipe,id=serial,path=serial -serial chardev:serial &
    machine_process=$!
    cat serial.out > serial.log &
    while kill -0 "$machine_process"; do
      if grep --quiet 'to skip' serial.log; then
        printf ' ' > serial.in
        break
      fi
      sleep 0.05
    done
    if wait "$machine_process"; then
      machine_status=0
    else
      machine_status=$?
    fi
    end_time=$(date +%s%N)
    duration=$(( (end_time - start_time) / 1000000 ))
    sed --expression='s/\x1b\[[0-9;=]*[A-Za-z]//g' serial.log \
      | tr --delete '\r' > console.log
    content_count=$(${count} -v text='${content}' -v start=0 console.log)
    root_count=$(${count} -v text='${root_content}' -v start=0 console.log)
    start_count=$(${count} -v text='${start_message}' -v start=1 console.log)
    path_count=$(${count} -v text='${volume_path}' -v start=0 console.log)
    if [ "$machine_status" -ne 0 ] || [ "$content_count" -ne 2 ] \
      || [ "$root_count" -ne 2 ] || [ "$start_count" -ne 1 ] \
      || [ "$path_count" -ne 2 ]; then
      cat console.log
      echo "error: end-to-end: status $machine_status, content $content_count/2," \
        "root $root_count/2, start $start_count/1, path $path_count/2"
      exit 1
    fi
    echo "end-to-end: logical volumes read twice through FAT and ext4," \
      "image started ($duration ms)"
  '';
  installPhase = ''
    touch "$out"
  '';
}
