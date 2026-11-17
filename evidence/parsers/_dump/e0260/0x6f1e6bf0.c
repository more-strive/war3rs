
void FUN_6f1e6bf0(void)

{
  int iVar1;
  int iVar2;
  int iVar3;
  uint uVar4;
  uint uVar5;
  undefined4 local_2c;
  uint local_28;
  int local_24;
  undefined4 local_20;
  int local_1c;
  int *local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c0b98;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_1c = FUN_6f1cfb10(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (local_1c != 0) {
    iVar1 = FUN_6f1d03d0();
    if (iVar1 != 0) {
      local_18 = (int *)FUN_6f1cec10();
      FUN_6f20be70();
      if (*(int *)(iVar1 + 0x34) != 0) {
        local_2c = 0;
        local_28 = 0;
        local_24 = 0;
        local_20 = 0;
        local_8 = 0;
        FUN_6f275d90(&local_2c);
        local_14 = FUN_6f1c3200();
        uVar5 = 0;
        uVar4 = local_28;
        if (local_28 != 0) {
          do {
            iVar1 = *(int *)(local_24 + uVar5 * 4);
            if (iVar1 != 0) {
              iVar2 = FUN_6f037350();
              if (iVar2 != 0) {
                iVar3 = 0;
                if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
                  iVar3 = iVar2;
                }
                if ((iVar3 != 0) && (*(int *)(iVar3 + 0x20) == 0)) {
                  FUN_6f26b980(7,iVar1,0);
                  if (local_18 == (int *)0x0) {
LAB_6f1e6cf5:
                    FUN_6f209ef0(iVar1);
                  }
                  else {
                    iVar2 = (**(code **)(*local_18 + 0x78))();
                    if (iVar2 != 0) goto LAB_6f1e6cf5;
                  }
                  FUN_6f26b710(7,1);
                  uVar4 = local_28;
                }
              }
            }
            uVar5 = uVar5 + 1;
          } while (uVar5 < uVar4);
        }
        local_8 = 0xffffffff;
        FUN_6f1bbf60();
      }
    }
  }
  ExceptionList = local_10;
  return;
}

