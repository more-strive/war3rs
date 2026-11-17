
undefined4 FUN_6f3c2a90(void)

{
  int iVar1;
  int in_ECX;
  undefined4 local_c;
  undefined4 local_8;
  
  iVar1 = FUN_6f34f3a0();
  iVar1 = *(int *)(iVar1 + 0x3bc);
  *(undefined4 *)(in_ECX + 0x10) = 0;
  if (iVar1 != 0) {
    local_c = DAT_6fbb9e04;
    local_8 = DAT_6fbb9e08;
    iVar1 = FUN_6f0bd460(&local_c);
    if (iVar1 != 0) {
      FUN_6f3c3370(1);
    }
  }
  return 1;
}

