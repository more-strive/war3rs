
undefined4 FUN_6f1e66f0(void)

{
  int *piVar1;
  undefined1 *puVar2;
  undefined1 local_10 [4];
  undefined4 local_c;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 == (int *)0x0) {
    return DAT_6fbb81d4;
  }
  puVar2 = local_10;
  (**(code **)(*piVar1 + 0xb8))(puVar2);
  FUN_6f03b720(puVar2);
  return local_c;
}

