
void FUN_6f275d90(uint *param_1)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  undefined4 *puVar4;
  uint uVar5;
  int iVar6;
  int in_ECX;
  int *piVar7;
  uint uVar8;
  undefined4 *puVar9;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8cd519;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f1bbf60(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  *param_1 = 0;
  param_1[1] = 0;
  param_1[2] = 0;
  if (*(int *)(in_ECX + 0x10) != 0) {
    FUN_6f1c8d30(*(int *)(in_ECX + 0x10));
    for (iVar2 = *(int *)(in_ECX + 0xc); 0 < iVar2; iVar2 = *(int *)(iVar2 + 4)) {
      piVar3 = *(int **)(iVar2 + 8);
      if (piVar3 != (int *)0x0) {
        uVar8 = param_1[1] + 1;
        if (*param_1 < uVar8) {
          uVar5 = param_1[3];
          if (uVar5 == 0) {
            uVar5 = FUN_6f1bf980(uVar8);
          }
          if (uVar8 % uVar5 != 0) {
            uVar8 = uVar8 + (uVar5 - uVar8 % uVar5);
          }
          FUN_6f1c8d30(uVar8);
        }
        piVar7 = (int *)(param_1[2] + param_1[1] * 4);
        param_1[1] = param_1[1] + 1;
        if (piVar7 == (int *)0x0) {
          piVar7 = (int *)0x0;
        }
        else {
          *piVar7 = 0;
        }
        local_8 = 0xffffffff;
        FUN_6f667470();
        (**(code **)(*piVar3 + 0x1c))();
        iVar6 = FUN_6f02fbf0();
        puVar4 = (undefined4 *)*piVar7;
        puVar9 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar3);
        if (puVar4 != puVar9) {
          if (puVar4 != (undefined4 *)0x0) {
            piVar1 = puVar4 + 1;
            *piVar1 = *piVar1 + -1;
            if (*piVar1 == 0) {
              (**(code **)*puVar4)();
            }
          }
          if (puVar9 != (undefined4 *)0x0) {
            piVar3[1] = piVar3[1] + 1;
          }
          *piVar7 = (int)puVar9;
        }
      }
    }
  }
  ExceptionList = local_10;
  return;
}

