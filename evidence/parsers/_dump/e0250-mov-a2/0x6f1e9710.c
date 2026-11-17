
undefined4
FUN_6f1e9710(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
            int *param_5)

{
  int iVar1;
  uint uVar2;
  undefined4 uVar3;
  undefined4 *puVar4;
  undefined4 *puVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  uint local_8;
  
  iVar1 = FUN_6f34f3a0();
  if ((iVar1 == 0) || (*(int *)(iVar1 + 0x3c8) == 0)) {
    return 0;
  }
  local_8 = FUN_6f399290(param_4);
  if (local_8 == 0) {
LAB_6f1e982c:
    puVar5 = &local_2c;
    (**(code **)(*param_5 + 0xb8))(puVar5);
    FUN_6f03b720(puVar5);
    local_20 = local_2c;
    local_1c = local_28;
    local_18 = local_24;
    iVar1 = FUN_6f680830(param_4,param_2,param_3,param_5);
    if ((iVar1 != 0) && (iVar1 != 0xdc)) {
      return 0;
    }
    puVar5 = &local_1c;
    puVar4 = &local_20;
  }
  else {
    puVar5 = &local_2c;
    (**(code **)(*param_5 + 0xb8))(puVar5);
    FUN_6f03b720(puVar5);
    local_14 = local_2c;
    local_10 = local_28;
    local_c = local_24;
    uVar2 = local_8 & 0x3ff;
    if ((local_8 & 6) == 0) {
      local_8 = uVar2;
      if ((char)uVar2 < '\0') {
        FUN_6f680830(param_4,param_2,param_3,param_5);
        iVar1 = FUN_6f1f1930();
        if (iVar1 != 0) goto LAB_6f1e97fe;
      }
      goto LAB_6f1e982c;
    }
    local_8 = uVar2;
    iVar1 = FUN_6f680830(param_4,param_2,param_3,param_5);
    if ((iVar1 == 0) || (iVar1 == 0xdc)) {
LAB_6f1e97fe:
      puVar5 = &local_10;
      puVar4 = &local_14;
    }
    else {
      if ((local_8 & 2) == 0) {
        return 0;
      }
      FUN_6f680620(param_4,param_2,param_3,&local_14,&local_10);
      iVar1 = FUN_6f1f1930();
      if (iVar1 == 0) goto LAB_6f1e982c;
      puVar5 = &local_10;
      uVar7 = 1;
      uVar6 = 1;
      if ((local_8 & 4) == 0) {
        uVar3 = FUN_6f673990(param_3,&local_14,puVar5,0);
        goto LAB_6f1e9893;
      }
      puVar4 = &local_14;
      param_5 = (int *)0x0;
    }
  }
  uVar7 = 1;
  uVar6 = 1;
  uVar3 = FUN_6f67e640(param_3,param_5,puVar4,puVar5,0,0);
LAB_6f1e9893:
  FUN_6f662bf0(uVar3,uVar6,uVar7);
  return 1;
}

