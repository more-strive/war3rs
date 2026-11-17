
undefined4 FUN_6f375ca0(int param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  int local_18;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dc4a8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if ((*(int *)(param_1 + 0xc) != 0) &&
     (iVar3 = *(int *)(*(int *)(param_1 + 0xc) + 0x6c), iVar3 != 0)) {
    iVar1 = FUN_6f34f3a0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    if ((iVar1 != 0) && (iVar3 = *(int *)(iVar3 + 0x124), iVar3 != 0)) {
      iVar2 = FUN_6f037810();
      if (iVar2 != 0) {
        FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
        local_18 = FUN_6f0576f0();
        iVar2 = FUN_6f0576f0();
        if (iVar2 == 0) {
          iVar2 = FUN_6f272600();
          if (local_18 == 0) {
            if (iVar2 != 0) {
              iVar2 = FUN_6f272bc0(iVar3);
              if (iVar2 != 0) goto LAB_6f375e57;
            }
            do {
              iVar2 = FUN_6f3a7730();
            } while (iVar2 != 0);
            iVar1 = FUN_6f350bb0(*(undefined4 *)(iVar1 + 0x210));
            if (iVar1 != 0) {
              FUN_6f356e50();
            }
            FUN_6f38f300();
            FUN_6f33bc20();
            FUN_6f275820(iVar3);
            FUN_6f2735e0(0);
            FUN_6f3599f0();
            ExceptionList = local_10;
            return 1;
          }
LAB_6f375e57:
          FUN_6f398520();
          FUN_6f379560(iVar3,0,0,0);
          ExceptionList = local_10;
          return 1;
        }
        iVar3 = FUN_6f2727f0(iVar3);
        if (iVar3 != 0) {
          local_28 = 0;
          local_24 = 0;
          local_20 = 0;
          local_1c = 0;
          local_8 = 0;
          FUN_6f275d90(&local_28);
          FUN_6f398520();
          FUN_6f379120(&local_28,0,1,0,0,0);
          local_8 = 0xffffffff;
          FUN_6f1bbf60();
          ExceptionList = local_10;
          return 1;
        }
      }
    }
  }
  ExceptionList = local_10;
  return 0;
}

