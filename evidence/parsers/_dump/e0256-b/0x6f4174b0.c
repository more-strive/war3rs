
void FUN_6f4174b0(void)

{
  undefined4 uVar1;
  int *piVar2;
  undefined4 uVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  int in_ECX;
  uint *puVar7;
  undefined4 *puVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  int local_18;
  int local_10;
  
  piVar2 = *(int **)(in_ECX + 0x30);
  if (piVar2 == (int *)0x0) {
    piVar2 = (int *)FUN_6f038ae0();
  }
  uVar3 = (**(code **)(*piVar2 + 0xec))();
  local_18 = *(int *)(in_ECX + 0xa0);
  local_10 = 0;
  if (0 < local_18) {
    puVar8 = (undefined4 *)(in_ECX + 0x11c);
    puVar7 = (uint *)(in_ECX + 0xc4);
    do {
      if ((puVar7[1] & *puVar7) == 0xffffffff) {
        iVar4 = 0;
      }
      else {
        iVar4 = FUN_6f044150();
      }
      uVar1 = *puVar8;
      if (iVar4 != 0) {
        uVar12 = 1;
        uVar11 = 1;
        uVar10 = 0;
        uVar9 = 1;
        uVar5 = FUN_6f53b860(1,0,1,1);
        iVar6 = FUN_6f46f440(uVar5,uVar9,uVar10,uVar11,uVar12);
        if ((iVar6 != 0) && (*(int *)(iVar6 + 0x30) == 0)) {
          FUN_6f038ae0();
        }
      }
      iVar6 = FUN_6f6ace60();
      if (((iVar6 != 0) || (iVar6 = FUN_6f63bb40(), iVar6 != 0)) ||
         (iVar6 = FUN_6f66ec30(), iVar6 != 0)) {
        FUN_6f358540(iVar4,uVar1,local_10,uVar3);
        local_10 = local_10 + 1;
      }
      puVar8 = puVar8 + 1;
      puVar7 = puVar7 + 3;
      local_18 = local_18 + -1;
    } while (local_18 != 0);
  }
  if (*(int *)(in_ECX + 0xa4) != 0) {
    FUN_6f359d20();
  }
  return;
}

