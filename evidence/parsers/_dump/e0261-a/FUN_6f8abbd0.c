
void FUN_6f8abbd0(int *param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int in_ECX;
  int *piVar4;
  int *piVar5;
  int *piVar6;
  undefined1 *puVar7;
  undefined1 local_24 [16];
  int *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f9425e0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  puVar7 = local_24;
  (**(code **)(*param_1 + 0xb8))(puVar7,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  FUN_6f03b720(puVar7);
  if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
    piVar4 = (int *)0x0;
  }
  else {
    piVar4 = (int *)FUN_6f044150();
  }
  local_14 = (int *)0x0;
  local_8 = 0;
  piVar6 = (int *)0x0;
  if (piVar4 != (int *)0x0) {
    FUN_6f6675d0();
    (**(code **)(*piVar4 + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      piVar4[1] = piVar4[1] + 1;
      piVar6 = piVar4;
      local_14 = piVar4;
    }
  }
  local_8 = 1;
  if (piVar6 != (int *)0x0) {
    iVar2 = FUN_6f038ae0();
    while (iVar2 != 0) {
      if (((*(uint *)(iVar2 + 0x5c) & 0x40000000) != 0) ||
         (iVar3 = FUN_6f46f440(0x42544c46,1,0,1,1), iVar3 != 0)) {
        FUN_6f8a8500(iVar2,param_1);
      }
      if ((piVar6[10] & piVar6[9]) == 0xffffffff) {
        piVar4 = (int *)0x0;
LAB_6f8abcbc:
        piVar5 = (int *)0x0;
      }
      else {
        piVar5 = (int *)FUN_6f044150();
        piVar4 = piVar5;
        if (piVar5 == (int *)0x0) goto LAB_6f8abcbc;
        FUN_6f6675d0();
        (**(code **)(*piVar5 + 0x1c))();
        iVar2 = FUN_6f02fbf0();
        if (iVar2 == 0) goto LAB_6f8abcbc;
      }
      if (piVar6 != piVar5) {
        piVar1 = piVar6 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*piVar6)();
        }
        piVar6 = piVar5;
        local_14 = piVar5;
        if ((piVar5 != (int *)0x0) && (piVar4 != (int *)0x0)) {
          piVar4[1] = piVar4[1] + 1;
        }
      }
      if (piVar6 == (int *)0x0) break;
      iVar2 = FUN_6f038ae0();
    }
  }
  local_8 = 0xffffffff;
  if (piVar6 != (int *)0x0) {
    piVar4 = piVar6 + 1;
    *piVar4 = *piVar4 + -1;
    if (*piVar4 == 0) {
      (**(code **)*piVar6)();
    }
  }
  ExceptionList = local_10;
  return;
}

