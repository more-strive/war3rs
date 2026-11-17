
void FUN_6f275b80(uint *param_1)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  int in_ECX;
  uint uVar4;
  
  if (param_1[2] != 0) {
    Ordinal_403(param_1[2],s__PAVCUnitSet___6fb887b0,0xfffffffe,0);
  }
  *param_1 = 0;
  param_1[1] = 0;
  param_1[2] = 0;
  if (*(int *)(in_ECX + 0x208) != 0) {
    FUN_6f274190(*(int *)(in_ECX + 0x208));
    iVar1 = *(int *)(in_ECX + 0x204);
    while (0 < iVar1) {
      if (iVar1 != -8) {
        uVar4 = param_1[1] + 1;
        if (*param_1 < uVar4) {
          uVar2 = param_1[3];
          if (uVar2 == 0) {
            uVar2 = FUN_6f270aa0(uVar4);
          }
          if (uVar4 % uVar2 != 0) {
            uVar4 = uVar4 + (uVar2 - uVar4 % uVar2);
          }
          FUN_6f274190(uVar4);
        }
        uVar4 = param_1[1];
        param_1[1] = uVar4 + 1;
        *(int *)(param_1[2] + uVar4 * 4) = iVar1 + 8;
      }
      iVar3 = in_ECX + 0x200;
      if (iVar1 != 0) {
        iVar3 = iVar1;
      }
      iVar1 = *(int *)(iVar3 + 4);
    }
  }
  return;
}

