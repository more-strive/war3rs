
void FUN_6f1f0ec0(undefined4 param_1,undefined4 *param_2,undefined4 *param_3)

{
  undefined4 uVar1;
  int iVar2;
  
  iVar2 = FUN_6f1d0010();
  if (iVar2 != 0) {
    uVar1 = *param_3;
    *(undefined4 *)(iVar2 + 0x24) = *param_2;
    *(undefined4 *)(iVar2 + 0x28) = uVar1;
  }
  return;
}

