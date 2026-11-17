
undefined4 FUN_6f36ec40(undefined4 *param_1,undefined4 *param_2)

{
  int *piVar1;
  int *piVar2;
  undefined4 *puVar3;
  bool bVar4;
  uint uVar5;
  int iVar6;
  int iVar7;
  int *in_ECX;
  bool bVar8;
  undefined1 local_90 [28];
  undefined8 local_74;
  undefined4 local_6c;
  int local_64;
  int local_60;
  undefined4 local_5c;
  int local_58;
  uint local_54;
  uint local_50;
  int local_4c;
  int local_48;
  undefined8 local_44;
  undefined4 local_3c;
  uint local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  int local_28;
  undefined4 local_24;
  int local_20;
  int local_1c;
  int local_18;
  int *local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dbb44;
  local_10 = ExceptionList;
  uVar5 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  if (in_ECX[0x5a] != 0) {
    return 1;
  }
  ExceptionList = &local_10;
  FUN_6f35ef40(in_ECX + 0x5a);
  local_8 = 0;
  if ((DAT_6fbe4238 == 0) || (*(int *)(DAT_6fbe4238 + 0x3e0) == 0)) {
    ExceptionList = local_10;
    return 0;
  }
  local_18 = FUN_6f34f3a0(uVar5);
  FUN_6f368d60();
  piVar2 = in_ECX + 0x91;
  bVar8 = false;
  local_24 = 0;
  local_20 = 0;
  if (in_ECX[0x91] != 0) {
    iVar6 = FUN_6f037810();
    if (iVar6 == 0) {
      in_ECX[0x90] = 0;
      puVar3 = (undefined4 *)*piVar2;
      if (puVar3 != (undefined4 *)0x0) {
        piVar1 = puVar3 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*puVar3)();
        }
        *piVar2 = 0;
      }
      bVar8 = true;
    }
    FUN_6f1d5720(*piVar2);
    local_8._0_1_ = 1;
    if ((local_14 != (int *)0x0) && (iVar6 = (**(code **)(*local_14 + 0x13c))(), iVar6 != 0)) {
      in_ECX[0x90] = 0;
      puVar3 = (undefined4 *)*piVar2;
      if (puVar3 != (undefined4 *)0x0) {
        piVar1 = puVar3 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*puVar3)();
        }
        *piVar2 = 0;
      }
      bVar8 = true;
    }
    local_8 = (uint)local_8._1_3_ << 8;
    if (local_14 != (int *)0x0) {
      piVar1 = local_14 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*local_14)();
      }
    }
  }
  in_ECX[0xe4] = 0;
  local_14 = *(int **)(local_18 + 0x210);
  local_1c = *(int *)(local_18 + 0x218);
  iVar6 = *(int *)(local_18 + 0x220);
  if (*(int *)(local_18 + 0x214) == 0) {
LAB_6f36edb6:
    local_58 = 0;
  }
  else {
    iVar7 = FUN_6f350bb0(*(int *)(local_18 + 0x214));
    local_58 = 1;
    if (iVar7 == 0) goto LAB_6f36edb6;
  }
  if (local_14 == (int *)0x0) {
LAB_6f36edd8:
    local_28 = 0;
  }
  else {
    iVar7 = FUN_6f350bb0(local_14);
    local_28 = 1;
    if (iVar7 == 0) goto LAB_6f36edd8;
  }
  if (local_1c == 0) {
LAB_6f36edfa:
    local_1c = 0;
  }
  else {
    iVar7 = FUN_6f350bb0(local_1c);
    local_1c = 1;
    if (iVar7 == 0) goto LAB_6f36edfa;
  }
  if (iVar6 == 0) {
LAB_6f36ee1f:
    local_18 = 0;
  }
  else {
    iVar6 = FUN_6f350bb0(iVar6);
    local_18 = 1;
    if (iVar6 == 0) goto LAB_6f36ee1f;
  }
  FUN_6f35fa80();
  uVar5 = 0x31;
  local_50 = 0x31;
  if ((local_1c != 0) || (local_58 != 0)) {
    uVar5 = 0x35;
    local_50 = 0x35;
  }
  if (local_18 != 0) {
    uVar5 = uVar5 | 0x80;
    local_50 = uVar5;
  }
  local_54 = local_54 | 3;
  if (local_28 == 0) {
    local_38 = 0x20000;
  }
  else {
    local_38 = *(uint *)((int)local_14 + 0x14);
    local_50 = uVar5 & (-(uint)((local_38 & 0x10000) != 0) & 0xfffefff0) + 0xffff &
               (-(uint)((local_38 & 0x8000) != 0) & 0xfffeffe0) + 0xffff &
               (-(uint)((local_38 & 0x40000000) != 0) & 0xfffefe00) + 0xffff |
               local_38 >> 0x15 & 0x100;
    local_34 = *(undefined4 *)((int)local_14 + 0x10);
    local_30 = FUN_6f399560();
    local_2c = FUN_6f3995d0();
  }
  iVar6 = FUN_6f366950(param_1,param_2,&local_54,local_28 == 0,0);
  if (iVar6 == 1) {
    if (local_48 != *piVar2) {
      bVar4 = true;
      local_20 = 1;
      if (*piVar2 != 0) {
        bVar8 = true;
      }
      local_24 = 1;
      goto LAB_6f36ef68;
    }
  }
  else if (iVar6 == 2) {
    local_24 = 1;
    if (*piVar2 != 0) {
      bVar8 = true;
    }
  }
  else if ((*piVar2 != 0) || (in_ECX[0x71] != 0)) {
    puVar3 = (undefined4 *)*piVar2;
    bVar8 = in_ECX[0x71] == 0;
    local_4c = 0;
    local_48 = 0;
    if (puVar3 != (undefined4 *)0x0) {
      piVar1 = puVar3 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*puVar3)();
      }
      *piVar2 = 0;
    }
    in_ECX[0x90] = 0;
  }
  bVar4 = false;
LAB_6f36ef68:
  in_ECX[0x71] = 0;
  if ((bVar4) || (bVar8)) {
    FUN_6f1fdaa0(local_48);
    local_8._0_1_ = 2;
    if (param_1 == (undefined4 *)0x0) {
      FUN_6f1d5020(local_48);
      if (param_2 == (undefined4 *)0x0) {
        FUN_6f35eea0(0x1a0066);
        local_8._0_1_ = 4;
        if (bVar8) {
          local_64 = in_ECX[0x90];
          local_60 = *piVar2;
          in_ECX[0x90] = 0;
          puVar3 = (undefined4 *)*piVar2;
          local_5c = 0;
          local_74 = local_44;
          local_6c = local_3c;
          if (puVar3 != (undefined4 *)0x0) {
            piVar1 = puVar3 + 1;
            *piVar1 = *piVar1 + -1;
            if (*piVar1 == 0) {
              (**(code **)*puVar3)();
            }
            *piVar2 = 0;
          }
          (**(code **)(*in_ECX + 0x10))(local_90);
        }
        if (local_20 != 0) {
          in_ECX[0x90] = local_4c;
          FUN_6f0380b0(local_48);
          local_64 = local_4c;
          local_60 = local_48;
          local_6c = local_3c;
          local_5c = 1;
          local_74 = local_44;
          (**(code **)(*in_ECX + 0x10))(local_90);
        }
      }
      else if (local_20 != 0) {
        FUN_6f35ef60();
        local_8._0_1_ = 5;
        in_ECX[0x90] = local_4c;
        FUN_6f0380b0(local_48);
        local_64 = local_4c;
        local_60 = local_48;
        local_6c = local_3c;
        local_5c = 1;
        local_74 = local_44;
        FUN_6f210b30(local_90);
      }
      local_8._0_1_ = 2;
      if (param_2 != (undefined4 *)0x0) {
        piVar2 = param_2 + 1;
        *piVar2 = *piVar2 + -1;
        if (*piVar2 == 0) {
          (**(code **)*param_2)();
        }
      }
    }
    else {
      FUN_6f35ee00();
      local_8._0_1_ = 6;
      if (bVar8) {
        local_64 = local_4c;
        in_ECX[0x90] = 0;
        puVar3 = (undefined4 *)*piVar2;
        local_60 = local_48;
        local_5c = 0;
        local_74 = local_44;
        local_6c = local_3c;
        if (puVar3 != (undefined4 *)0x0) {
          piVar1 = puVar3 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*puVar3)();
          }
          *piVar2 = 0;
        }
        (**(code **)(*in_ECX + 0x10))(local_90);
      }
      if (local_20 != 0) {
        local_60 = local_48;
        local_64 = local_4c;
        local_5c = 1;
        local_74 = local_44;
        local_6c = local_3c;
        in_ECX[0x90] = local_4c;
        FUN_6f0380b0(local_48);
        (**(code **)(*in_ECX + 0x10))(local_90);
      }
    }
    local_8 = (uint)local_8._1_3_ << 8;
    if (param_1 != (undefined4 *)0x0) {
      piVar2 = param_1 + 1;
      *piVar2 = *piVar2 + -1;
      if (*piVar2 == 0) {
        (**(code **)*param_1)();
      }
    }
  }
  ExceptionList = local_10;
  return local_24;
}

