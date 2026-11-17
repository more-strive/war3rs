
undefined4 FUN_6f379b40(uint param_1)

{
  int *piVar1;
  int *piVar2;
  int *piVar3;
  undefined4 *puVar4;
  int iVar5;
  undefined4 uVar6;
  int iVar7;
  uint uVar8;
  int *piVar9;
  int *piVar10;
  int *piVar11;
  uint uVar12;
  uint uVar13;
  bool bVar14;
  uint local_6c;
  uint local_68;
  uint local_64;
  uint local_60;
  undefined4 local_5c;
  uint local_58;
  int *local_54;
  undefined4 local_50;
  uint local_4c;
  uint local_48;
  int *local_44;
  uint local_40;
  int *local_3c;
  uint local_38;
  int local_34;
  uint local_2c;
  int local_28;
  int *local_24;
  int local_20;
  undefined4 local_1c;
  uint local_18;
  char local_11;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dc6e1;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar5 = FUN_6f34f3a0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (((*(int *)(iVar5 + 0x2a0) == 0) || (local_6c = FUN_6f30e9a0(), local_6c != 0)) ||
     (10 < param_1)) {
    ExceptionList = local_10;
    return 0;
  }
  local_28 = DAT_6fbe4238;
  local_68 = local_6c;
  local_64 = local_6c;
  local_60 = local_6c;
  local_8 = local_6c;
  iVar5 = FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
  local_1c = *(undefined4 *)(iVar5 + 0x34);
  local_18 = (uint)*(byte *)(iVar5 + 0x30);
  iVar5 = FUN_6f272610();
  local_3c = (int *)FUN_6f0576f0();
  if (local_3c == (int *)0x0) {
    local_20 = 0xc;
  }
  else {
    local_20 = 0xc - iVar5;
  }
  FUN_6f677e90();
  local_24 = (int *)FUN_6f272380();
  FUN_6f272340(param_1,&local_6c);
  local_38 = local_68;
  local_4c = 0;
  local_48 = 0;
  local_44 = (int *)0x0;
  local_40 = 0;
  uVar8 = 0;
  local_34 = 0;
  local_5c = 0;
  local_58 = 0;
  local_54 = (int *)0x0;
  local_50 = 0;
  local_8 = CONCAT31(local_8._1_3_,2);
  local_2c = 0;
  if (local_68 == 0) goto LAB_6f37a076;
  do {
    if (local_20 == 0) break;
    piVar9 = *(int **)(local_64 + local_2c * 4);
    if ((piVar9 != (int *)0x0) && (iVar5 = FUN_6f037350(), uVar8 = local_58, iVar5 != 0)) {
      iVar7 = 0;
      if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
        iVar7 = iVar5;
      }
      if ((iVar7 != 0) && (*(int *)(iVar7 + 0x20) == 0)) {
        uVar8 = piVar9[0x18];
        uVar13 = (uint)piVar9[0x17] >> 4 & 1;
        iVar5 = (**(code **)(*piVar9 + 0x13c))();
        if ((iVar5 == 0) &&
           ((((*(byte *)(piVar9 + 8) & 1) == 0 || (uVar13 != 0)) || ((uVar8 >> 5 & 1) != 0)))) {
          uVar8 = local_18;
          uVar6 = (**(code **)(*piVar9 + 0xec))(local_18);
          iVar5 = FUN_6f1ccf30(uVar6,uVar8);
          if (iVar5 != 0) {
            if (uVar13 == 0) {
              FUN_6f24a530(piVar9);
              FUN_6f1bde60(piVar9);
              uVar8 = local_58;
            }
            else {
              iVar5 = FUN_6f46ffc0();
              uVar8 = local_58;
              if ((iVar5 != 0) && (iVar7 = FUN_6f037810(), uVar8 = local_58, iVar7 != 0)) {
                uVar13 = 0;
                if (local_58 != 0) {
                  do {
                    if (local_54[uVar13] == iVar5) break;
                    uVar13 = uVar13 + 1;
                  } while (uVar13 < local_58);
                }
                if (uVar13 == local_58) {
                  FUN_6f24a530(iVar5);
                  FUN_6f1bde60(iVar5);
                  uVar8 = local_58;
                }
              }
            }
            goto LAB_6f379d71;
          }
        }
        FUN_6f274c60(piVar9,local_18,0,1);
        local_34 = 1;
        uVar8 = local_58;
      }
    }
LAB_6f379d71:
    local_2c = local_2c + 1;
  } while (local_2c < local_38);
  if (uVar8 != 0) {
    local_2c = local_58;
    piVar9 = local_54;
    do {
      uVar8 = local_48 + 1;
      if (local_4c < uVar8) {
        uVar13 = local_40;
        if (local_40 == 0) {
          if (uVar8 < 0x40) {
            uVar13 = uVar8;
            for (uVar12 = local_48 & uVar8; uVar12 != 0; uVar12 = uVar12 - 1 & uVar12) {
              uVar13 = uVar12;
            }
            if (uVar13 == 0) {
              uVar13 = 1;
            }
          }
          else {
            local_40 = 0x40;
            uVar13 = 0x40;
          }
        }
        if (uVar8 % uVar13 != 0) {
          uVar8 = uVar8 + (uVar13 - uVar8 % uVar13);
        }
        FUN_6f1c8d30(uVar8);
      }
      piVar10 = local_44 + local_48;
      local_48 = local_48 + 1;
      if (piVar10 == (int *)0x0) {
        piVar10 = (int *)0x0;
      }
      else {
        *piVar10 = 0;
      }
      piVar2 = (int *)*piVar9;
      local_8 = CONCAT31(local_8._1_3_,2);
      if (piVar2 == (int *)0x0) {
LAB_6f379e40:
        piVar11 = (int *)0x0;
      }
      else {
        FUN_6f667470();
        (**(code **)(*piVar2 + 0x1c))();
        iVar5 = FUN_6f02fbf0();
        piVar11 = piVar2;
        if (iVar5 == 0) goto LAB_6f379e40;
      }
      piVar3 = (int *)*piVar10;
      if (piVar3 != piVar11) {
        if (piVar3 != (int *)0x0) {
          piVar1 = piVar3 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*piVar3)();
          }
        }
        if ((piVar11 != (int *)0x0) && (piVar2 != (int *)0x0)) {
          piVar2[1] = piVar2[1] + 1;
        }
        *piVar10 = (int)piVar11;
      }
      piVar9 = piVar9 + 1;
      local_2c = local_2c - 1;
    } while (local_2c != 0);
    FUN_6f379120(&local_4c,0,1,0,0,0);
    param_1 = 1;
    uVar8 = local_48;
    piVar9 = local_44;
    goto LAB_6f37a07d;
  }
  if (local_48 != 0) {
    local_11 = '\x03';
    FUN_6f373c00(*(undefined2 *)(local_28 + 0x28),&local_4c,&local_11,local_3c,local_20,1,1,0,0);
    uVar8 = local_18;
    if (local_11 != '\x01') {
      FUN_6f271ab0(local_18,0);
    }
    piVar9 = local_44;
    if (local_48 != 0) {
      local_3c = (int *)*local_44;
      if (local_11 == '\x03') {
        if (((((local_48 == 1) && (local_24 == local_3c)) && (iVar5 = FUN_6f037810(), iVar5 != 0))
            && ((iVar5 = (**(code **)(*local_24 + 0x1b0))(), iVar5 != 0 &&
                ((*(byte *)(local_24 + 8) & 1) == 0)))) &&
           (((*(byte *)(local_24 + 0x17) & 0x10) == 0 && ((*(byte *)(local_24 + 0x18) & 0x20) == 0))
           )) {
          uVar6 = (**(code **)(*local_24 + 0xec))(uVar8);
          iVar5 = FUN_6f1ccf30(uVar6,uVar8);
          if (iVar5 == 0) goto LAB_6f379f56;
          bVar14 = true;
        }
        else {
LAB_6f379f56:
          bVar14 = false;
        }
        do {
          if (bVar14) break;
          FUN_6f34f3a0();
          iVar5 = FUN_6f3a7730();
        } while (iVar5 != 0);
        piVar10 = (int *)0x0;
        if (bVar14) {
          piVar10 = local_3c;
        }
        FUN_6f271ab0(local_18,piVar10);
      }
      else {
        do {
          FUN_6f34f3a0();
          iVar5 = FUN_6f3a7730();
        } while (iVar5 != 0);
      }
      uVar8 = local_48;
      FUN_6f78bfc0(4,FUN_6f37a7d0);
      uVar13 = 0;
      if (uVar8 != 0) {
        do {
          iVar5 = piVar9[uVar13];
          if (iVar5 != 0) {
            FUN_6f26ff80(iVar5,local_18,0,1,1);
          }
          uVar13 = uVar13 + 1;
        } while (uVar13 < uVar8);
      }
      piVar10 = (int *)FUN_6f272380();
      if ((piVar10 != (int *)0x0) && (iVar5 = FUN_6f037350(), iVar5 != 0)) {
        iVar7 = 0;
        if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
          iVar7 = iVar5;
        }
        if ((iVar7 != 0) && (*(int *)(iVar7 + 0x20) == 0)) {
          (**(code **)(*piVar10 + 0x194))(1,1,0,0,0xffffffff);
        }
      }
      FUN_6f2758f0();
      bVar14 = local_34 == 0;
      if (bVar14) {
        FUN_6f69f8d0();
      }
      FUN_6f2735e0(bVar14);
      FUN_6f3599f0();
      param_1 = 1;
      goto LAB_6f37a07d;
    }
  }
LAB_6f37a076:
  param_1 = 0;
  uVar8 = local_48;
  piVar9 = local_44;
LAB_6f37a07d:
  piVar10 = local_54;
  uVar12 = 0;
  local_8 = CONCAT31(local_8._1_3_,1);
  uVar13 = local_58;
  if (local_58 != 0) {
    do {
      puVar4 = (undefined4 *)piVar10[uVar12];
      if (puVar4 != (undefined4 *)0x0) {
        piVar2 = puVar4 + 1;
        *piVar2 = *piVar2 + -1;
        if (*piVar2 == 0) {
          (**(code **)*puVar4)();
          uVar13 = local_58;
        }
      }
      uVar12 = uVar12 + 1;
      uVar8 = local_48;
    } while (uVar12 < uVar13);
  }
  if (local_54 != (int *)0x0) {
    Ordinal_403(local_54,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  uVar13 = 0;
  local_8 = local_8 & 0xffffff00;
  if (uVar8 != 0) {
    do {
      puVar4 = (undefined4 *)piVar9[uVar13];
      if (puVar4 != (undefined4 *)0x0) {
        piVar10 = puVar4 + 1;
        *piVar10 = *piVar10 + -1;
        if (*piVar10 == 0) {
          (**(code **)*puVar4)();
        }
      }
      uVar13 = uVar13 + 1;
    } while (uVar13 < uVar8);
  }
  if (piVar9 != (int *)0x0) {
    Ordinal_403(piVar9,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  uVar8 = 0;
  local_8 = 0xffffffff;
  if (local_68 != 0) {
    do {
      puVar4 = *(undefined4 **)(local_64 + uVar8 * 4);
      if (puVar4 != (undefined4 *)0x0) {
        piVar9 = puVar4 + 1;
        *piVar9 = *piVar9 + -1;
        if (*piVar9 == 0) {
          (**(code **)*puVar4)();
        }
      }
      uVar8 = uVar8 + 1;
    } while (uVar8 < local_68);
  }
  if (local_64 != 0) {
    Ordinal_403(local_64,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  ExceptionList = local_10;
  return param_1;
}

