
void FUN_6f3aa5e0(void)

{
  int *piVar1;
  undefined4 *puVar2;
  int iVar3;
  int *in_ECX;
  int iVar4;
  int iVar5;
  uint uVar6;
  uint uVar7;
  undefined4 local_54;
  uint local_50;
  int local_4c;
  undefined4 local_48;
  undefined4 local_44;
  uint local_40;
  int local_3c;
  undefined4 local_38;
  undefined4 *local_34;
  int local_30;
  uint local_2c;
  uint local_28;
  uint local_20;
  uint local_1c;
  uint local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e0a98;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  (**(code **)(*in_ECX + 0x70))(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  uVar6 = 0;
  local_18 = 0;
  FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
  local_54 = 0;
  local_50 = 0;
  local_4c = 0;
  local_48 = 0;
  local_8 = 0;
  FUN_6f275b80(&local_54);
  local_30 = FUN_6f272600();
  local_2c = local_50;
  local_1c = 0;
  if (local_50 != 0) {
    do {
      if (0xb < uVar6) break;
      local_44 = 0;
      local_40 = 0;
      local_20 = (uint)(*(int *)(local_4c + local_1c * 4) == local_30);
      local_3c = 0;
      local_38 = 0;
      local_8 = CONCAT31(local_8._1_3_,1);
      FUN_6f275d90(&local_44);
      local_28 = local_40;
      local_14 = 0;
      iVar3 = DAT_6fbe40a8;
      if (local_40 != 0) {
        do {
          if (0xb < uVar6) break;
          puVar2 = *(undefined4 **)(local_3c + local_14 * 4);
          if (puVar2 != (undefined4 *)0x0) {
            puVar2[1] = puVar2[1] + 1;
            iVar3 = DAT_6fbe40a8;
          }
          local_8._0_1_ = 2;
          local_34 = puVar2;
          if (puVar2 != (undefined4 *)0x0) {
            uVar7 = puVar2[3];
            if ((int)uVar7 < 0) {
              if ((uVar7 & 0x7fffffff) < *(uint *)(iVar3 + 0x3c)) {
                iVar4 = *(int *)(*(int *)(iVar3 + 0x2c) + uVar7 * 8);
                uVar6 = local_18;
                goto joined_r0x6f3aa721;
              }
            }
            else if (uVar7 < *(uint *)(iVar3 + 0x1c)) {
              iVar4 = *(int *)(*(int *)(iVar3 + 0xc) + uVar7 * 8);
joined_r0x6f3aa721:
              if (iVar4 == -2) {
                if ((int)uVar7 < 0) {
                  iVar4 = *(int *)(iVar3 + 0x2c);
                  uVar7 = uVar7 & 0x7fffffff;
                }
                else {
                  iVar4 = *(int *)(iVar3 + 0xc);
                }
                iVar4 = *(int *)(iVar4 + 4 + uVar7 * 8);
                iVar5 = 0;
                if (*(int *)(iVar4 + 0x18) == puVar2[4]) {
                  iVar5 = iVar4;
                }
                if (iVar5 != 0) {
                  iVar4 = 0;
                  if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
                    iVar4 = iVar5;
                  }
                  if ((iVar4 != 0) && (*(int *)(iVar4 + 0x20) == 0)) {
                    FUN_6f3bcd60(uVar6 % 6,uVar6 / 6,puVar2,local_20);
                    local_18 = uVar6 + 1;
                    iVar3 = DAT_6fbe40a8;
                  }
                }
              }
            }
          }
          uVar6 = local_14;
          local_8 = CONCAT31(local_8._1_3_,1);
          if (puVar2 != (undefined4 *)0x0) {
            piVar1 = puVar2 + 1;
            *piVar1 = *piVar1 + -1;
            iVar3 = DAT_6fbe40a8;
            if (*piVar1 == 0) {
              (**(code **)*puVar2)();
              iVar3 = DAT_6fbe40a8;
            }
          }
          local_14 = uVar6 + 1;
          uVar6 = local_18;
        } while (local_14 < local_28);
      }
      uVar7 = 0;
      local_8 = local_8 & 0xffffff00;
      if (local_40 != 0) {
        do {
          puVar2 = *(undefined4 **)(local_3c + uVar7 * 4);
          if (puVar2 != (undefined4 *)0x0) {
            piVar1 = puVar2 + 1;
            *piVar1 = *piVar1 + -1;
            if (*piVar1 == 0) {
              (**(code **)*puVar2)();
            }
          }
          uVar7 = uVar7 + 1;
        } while (uVar7 < local_40);
      }
      if (local_3c != 0) {
        Ordinal_403(local_3c,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
      }
      local_1c = local_1c + 1;
    } while (local_1c < local_2c);
  }
  if (local_4c != 0) {
    Ordinal_403(local_4c,s__PAVCUnitSet___6fb887b0,0xfffffffe,0);
  }
  ExceptionList = local_10;
  return;
}

