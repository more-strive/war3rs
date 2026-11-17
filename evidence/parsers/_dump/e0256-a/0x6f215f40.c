
void FUN_6f215f40(undefined4 param_1,uint param_2)

{
  int iVar1;
  undefined4 uVar2;
  uint uVar3;
  
  FUN_6f211930(param_1,0);
  FUN_6f04f110(5);
  if ((param_2 & 0x20) == 0) {
    for (iVar1 = FUN_6f323bd0(); iVar1 != 0; iVar1 = iVar1 + -1) {
      uVar3 = param_2;
      uVar2 = FUN_6f323bf0(param_2);
      FUN_6f215f40(uVar2,uVar3);
    }
  }
  if (((param_2 & 8) != 0) && (iVar1 = FUN_6f3272e0(), iVar1 != 0)) {
    do {
      iVar1 = iVar1 + -1;
      uVar3 = param_2 | 2;
      uVar2 = FUN_6f327320(0);
      FUN_6f215f40(uVar2,uVar3);
    } while (iVar1 != 0);
  }
  FUN_6f771125();
  return;
}

