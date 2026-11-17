
void FUN_6f272150(code *param_1)

{
  int *piVar1;
  undefined4 *puVar2;
  uint uVar3;
  uint uVar4;
  int iVar5;
  int in_ECX;
  int iVar6;
  uint uVar7;
  undefined4 local_20;
  uint local_1c;
  int local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8cd1a8;
  local_10 = ExceptionList;
  uVar4 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  if (*(int *)(in_ECX + 0x10) != 0) {
    local_20 = 0;
    local_1c = 0;
    local_18 = 0;
    local_14 = 0;
    local_8 = 0;
    FUN_6f275d90(&local_20);
    uVar3 = local_1c;
    uVar7 = 0;
    if (local_1c != 0) {
      do {
        if ((*(int *)(local_18 + uVar7 * 4) != 0) && (iVar5 = FUN_6f037350(uVar4), iVar5 != 0)) {
          iVar6 = 0;
          if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
            iVar6 = iVar5;
          }
          if (((iVar6 != 0) && (*(int *)(iVar6 + 0x20) == 0)) && (iVar5 = (*param_1)(), iVar5 == 0))
          break;
        }
        uVar7 = uVar7 + 1;
      } while (uVar7 < uVar3);
    }
    uVar4 = 0;
    local_8 = 0xffffffff;
    if (local_1c != 0) {
      do {
        puVar2 = *(undefined4 **)(local_18 + uVar4 * 4);
        if (puVar2 != (undefined4 *)0x0) {
          piVar1 = puVar2 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*puVar2)();
          }
        }
        uVar4 = uVar4 + 1;
      } while (uVar4 < local_1c);
    }
    if (local_18 != 0) {
      Ordinal_403(local_18,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
    }
  }
  ExceptionList = local_10;
  return;
}

