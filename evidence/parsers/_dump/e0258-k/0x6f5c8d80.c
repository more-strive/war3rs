
int FUN_6f5c8d80(int param_1)

{
  int *piVar1;
  undefined4 *puVar2;
  int iVar3;
  undefined4 uVar4;
  int *piVar5;
  int in_ECX;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f91bd18;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if ((*(uint *)(in_ECX + 0x98) & *(uint *)(in_ECX + 0x94)) != 0xffffffff) {
    iVar3 = FUN_6f044150(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    if (iVar3 != 0) {
      FUN_6f03afb0(&DAT_6fbeb478);
      if (*(int *)(in_ECX + 0x80) != 0) {
        iVar3 = FUN_6f037350();
        if (iVar3 != 0) {
          uVar7 = 0;
          uVar6 = 1;
          uVar4 = FUN_6f0529d0(&DAT_6fbb81d8);
          FUN_6f045600(uVar4,uVar6,uVar7);
          goto LAB_6f5c8e7c;
        }
      }
      uVar4 = FUN_6f0529d0(&DAT_6fbb81d8);
      piVar5 = (int *)FUN_6f03af40(&local_14,&DAT_6fbb81d0,uVar4);
      local_8 = 0;
      if (*piVar5 != 0) {
        piVar1 = (int *)(*piVar5 + 4);
        *piVar1 = *piVar1 + 1;
      }
      puVar2 = *(undefined4 **)(in_ECX + 0x80);
      if (puVar2 != (undefined4 *)0x0) {
        piVar1 = puVar2 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*puVar2)();
        }
      }
      *(int *)(in_ECX + 0x80) = *piVar5;
      local_8 = 0xffffffff;
      if (local_14 != (undefined4 *)0x0) {
        piVar5 = local_14 + 1;
        *piVar5 = *piVar5 + -1;
        if (*piVar5 == 0) {
          (**(code **)*local_14)();
        }
      }
    }
  }
LAB_6f5c8e7c:
  if (*(int *)(in_ECX + 0x6c) < param_1) {
    param_1 = *(int *)(in_ECX + 0x6c);
  }
  *(int *)(in_ECX + 0x6c) = *(int *)(in_ECX + 0x6c) - param_1;
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  thunk_FUN_6f359920();
  if (*(int *)(in_ECX + 0x6c) == 0) {
    piVar5 = *(int **)(in_ECX + 0x30);
    if (piVar5 == (int *)0x0) {
      piVar5 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar5 + 0x124))(&DAT_6fbb81d4);
  }
  ExceptionList = local_10;
  return param_1;
}

