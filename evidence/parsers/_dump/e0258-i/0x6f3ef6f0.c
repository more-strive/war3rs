
void FUN_6f3ef680(void)

{
  uint uVar1;
  int iVar2;
  int *piVar3;
  int *piVar4;
  int iVar5;
  undefined4 *local_1c;
  undefined4 *local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e6498;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  FUN_6f37cf30(&local_1c);
  if (local_1c != (undefined4 *)0x0) {
    local_1c[1] = local_1c[1] + 1;
  }
  local_8 = 0;
  if (local_1c != (undefined4 *)0x0) {
    piVar3 = local_1c + 1;
    *piVar3 = *piVar3 + -1;
    if (*piVar3 == 0) {
      (**(code **)*local_1c)(uVar1);
    }
  }
  if ((local_1c != (undefined4 *)0x0) && (iVar2 = FUN_6f46f440(0x41676d62,1,0,1,1), iVar2 != 0)) {
    FUN_6f3c6870(iVar2);
    local_8._0_1_ = 1;
    if (local_14 == (undefined4 *)0x0) {
      FUN_6f3c6e10(iVar2);
      local_8._0_1_ = 2;
      if (((local_18 != (undefined4 *)0x0) && ((local_1c[0x17] & 0x100) != 0)) &&
         (iVar2 = FUN_6f3f9d10(), iVar2 != 0)) {
        FUN_6f414cb0(iVar2);
        FUN_6f3fcb50();
        FUN_6f417b30();
      }
      local_8._0_1_ = 1;
      if (local_18 != (undefined4 *)0x0) {
        piVar3 = local_18 + 1;
        *piVar3 = *piVar3 + -1;
        if (*piVar3 == 0) {
          (**(code **)*local_18)();
        }
      }
    }
    else if (((local_14[0x34] & local_14[0x33]) != 0xffffffff) &&
            (piVar3 = (int *)FUN_6f044150(), piVar3 != (int *)0x0)) {
      piVar4 = (int *)FUN_6f038ae0();
      iVar2 = (**(code **)(*piVar3 + 0xec))();
      iVar5 = (**(code **)(*piVar4 + 0xec))();
      if (iVar2 == iVar5) {
        FUN_6f414cb0(piVar3);
        FUN_6f3fcb50();
        FUN_6f417b30();
      }
    }
    local_8 = (uint)local_8._1_3_ << 8;
    if (local_14 != (undefined4 *)0x0) {
      piVar3 = local_14 + 1;
      *piVar3 = *piVar3 + -1;
      if (*piVar3 == 0) {
        (**(code **)*local_14)();
      }
    }
  }
  local_8 = 0xffffffff;
  if (local_1c != (undefined4 *)0x0) {
    piVar3 = local_1c + 1;
    *piVar3 = *piVar3 + -1;
    if (*piVar3 == 0) {
      (**(code **)*local_1c)();
    }
  }
  ExceptionList = local_10;
  return;
}

