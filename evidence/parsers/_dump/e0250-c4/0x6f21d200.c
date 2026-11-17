
undefined4 FUN_6f21d200(undefined4 param_1,undefined4 param_2,int *param_3)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  undefined4 *puVar4;
  int iVar5;
  undefined4 local_50;
  int local_4c;
  undefined4 *local_44;
  undefined4 local_40;
  int *local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c42f0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if (param_3 != (int *)0x0) {
    iVar3 = FUN_6f037350(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    if (iVar3 != 0) {
      iVar5 = 0;
      if (*(int *)(iVar3 + 0xc) == 0x2b61676c) {
        iVar5 = iVar3;
      }
      if ((iVar5 != 0) && (*(int *)(iVar5 + 0x20) == 0)) {
        FUN_6f34f3a0();
        iVar3 = FUN_6f399290(param_1);
        if (iVar3 == 0) {
          iVar3 = 4;
        }
        puVar4 = &local_24;
        (**(code **)(*param_3 + 0xb8))(puVar4);
        FUN_6f03b720(puVar4);
        puVar4 = (undefined4 *)
                 Ordinal_401(0x10,
                             "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Game/CGroup.cpp"
                             ,0x1df,0);
        if (puVar4 == (undefined4 *)0x0) {
          puVar4 = (undefined4 *)0x0;
        }
        else {
          puVar4[1] = 0;
          puVar4[2] = 0xffffffff;
          puVar4[3] = 0xffffffff;
          *puVar4 = CMoveReq::vftable;
        }
        if (puVar4 != (undefined4 *)0x0) {
          puVar4[1] = puVar4[1] + 1;
        }
        local_8 = 0;
        local_14 = puVar4;
        FUN_6f7732d0();
        FUN_6f773630(local_24,local_20,0);
        local_18 = 0;
        local_30 = local_24;
        local_2c = local_20;
        local_50 = param_1;
        local_34 = param_2;
        local_8 = CONCAT31(local_8._1_3_,1);
        local_38 = 0;
        local_28 = 0;
        local_40 = 0;
        local_3c = param_3;
        local_4c = iVar3;
        local_44 = puVar4;
        FUN_6f2110e0(FUN_6f216170,0xc,&local_50);
        FUN_6f2110e0(FUN_6f216600,0xc,&local_50);
        uVar2 = local_28;
        local_8 = 0xffffffff;
        if (puVar4 != (undefined4 *)0x0) {
          piVar1 = puVar4 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*puVar4)();
          }
        }
        ExceptionList = local_10;
        return uVar2;
      }
    }
  }
  ExceptionList = local_10;
  return 1;
}

