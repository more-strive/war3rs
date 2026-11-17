
undefined4 FUN_6f214810(void)

{
  int iVar1;
  undefined4 uVar2;
  int in_ECX;
  
  FUN_6f34f3a0();
  iVar1 = FUN_6f350a70();
  if (iVar1 == 0) {
    return 0;
  }
  if (*(int *)(in_ECX + 0x24) == 0) {
    uVar2 = FUN_6f0909c0(0,0,in_ECX);
    *(undefined4 *)(in_ECX + 0x24) = uVar2;
    if ((*(uint *)(in_ECX + 0x2c) & *(uint *)(in_ECX + 0x28)) == 0xffffffff) {
      uVar2 = 0;
    }
    else {
      uVar2 = FUN_6f044150();
    }
    FUN_6f3b3d50(uVar2);
    (**(code **)(**(int **)(in_ECX + 0x24) + 0xd0))();
  }
  return *(undefined4 *)(in_ECX + 0x24);
}

