
void FUN_6f039900(undefined4 param_1)

{
  undefined4 uVar1;
  int iVar2;
  
  iVar2 = FUN_6f037350();
  uVar1 = *(undefined4 *)(iVar2 + 0x78);
  *(undefined4 *)(iVar2 + 0x78) = param_1;
  FUN_6f10d5d0(uVar1,0);
  return;
}

