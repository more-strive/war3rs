
void FUN_6f2110e0(code *param_1,uint param_2,undefined4 param_3)

{
  int *piVar1;
  undefined4 *puVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  uint uVar6;
  int iVar7;
  int iVar8;
  uint uVar9;
  undefined4 local_24;
  uint local_20;
  int local_1c;
  undefined4 local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8c3608;
  local_10 = ExceptionList;
  uVar3 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_24 = 0;
  local_20 = 0;
  local_1c = 0;
  local_18 = 0;
  local_8 = 0;
  FUN_6f275d90(&local_24);
  if (local_20 < param_2) {
    param_2 = local_20;
  }
  uVar9 = 0;
  iVar8 = DAT_6fbe40a8;
  if (param_2 != 0) {
    do {
      iVar5 = *(int *)(local_1c + uVar9 * 4);
      if (iVar5 != 0) {
        uVar6 = *(uint *)(iVar5 + 0xc);
        if ((int)uVar6 < 0) {
          local_14 = uVar6 & 0x7fffffff;
          if (local_14 < *(uint *)(iVar8 + 0x3c)) {
            iVar4 = *(int *)(*(int *)(iVar8 + 0x2c) + uVar6 * 8);
            iVar8 = DAT_6fbe40a8;
            goto joined_r0x6f2111a1;
          }
        }
        else if (uVar6 < *(uint *)(iVar8 + 0x1c)) {
          iVar4 = *(int *)(*(int *)(iVar8 + 0xc) + uVar6 * 8);
joined_r0x6f2111a1:
          if (iVar4 == -2) {
            if ((int)uVar6 < 0) {
              iVar4 = *(int *)(iVar8 + 0x2c);
              uVar6 = uVar6 & 0x7fffffff;
            }
            else {
              iVar4 = *(int *)(iVar8 + 0xc);
            }
            iVar4 = *(int *)(iVar4 + 4 + uVar6 * 8);
            iVar7 = 0;
            if (*(int *)(iVar4 + 0x18) == *(int *)(iVar5 + 0x10)) {
              iVar7 = iVar4;
            }
            if (iVar7 != 0) {
              iVar4 = 0;
              if (*(int *)(iVar7 + 0xc) == 0x2b61676c) {
                iVar4 = iVar7;
              }
              if (((iVar4 != 0) && (*(int *)(iVar4 + 0x20) == 0)) &&
                 (iVar5 = (*param_1)(iVar5,param_3,uVar3), iVar8 = DAT_6fbe40a8, iVar5 == 0)) break;
            }
          }
        }
      }
      uVar9 = uVar9 + 1;
    } while (uVar9 < param_2);
  }
  uVar3 = 0;
  local_8 = 0xffffffff;
  if (local_20 != 0) {
    do {
      puVar2 = *(undefined4 **)(local_1c + uVar3 * 4);
      if (puVar2 != (undefined4 *)0x0) {
        piVar1 = puVar2 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*puVar2)();
        }
      }
      uVar3 = uVar3 + 1;
    } while (uVar3 < local_20);
  }
  if (local_1c != 0) {
    Ordinal_403(local_1c,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  ExceptionList = local_10;
  return;
}

