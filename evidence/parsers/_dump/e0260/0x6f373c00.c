
void FUN_6f373c00(undefined4 *param_1,uint *param_2,char *param_3,int *param_4,uint param_5,
                 int *param_6,int param_7,int param_8,int param_9)

{
  int *piVar1;
  int *piVar2;
  uint *puVar3;
  uint uVar4;
  int *piVar5;
  int iVar6;
  undefined4 uVar7;
  uint uVar8;
  undefined4 *puVar9;
  int iVar10;
  int *piVar11;
  char cVar12;
  int iVar13;
  undefined4 *puVar14;
  uint local_44;
  uint local_40;
  int local_3c;
  uint local_38;
  undefined4 local_34;
  int local_30;
  int local_2c;
  uint local_28;
  int *local_24;
  int local_20;
  int local_1c;
  int local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  puVar3 = param_2;
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dc2fa;
  local_10 = ExceptionList;
  uVar4 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  uVar8 = param_2[1];
  if (uVar8 == 0) {
    return;
  }
  local_34 = DAT_6fbe4238;
  ExceptionList = &local_10;
  local_14 = uVar8;
  FUN_6f1c3330(param_1);
  if (param_6 == (int *)0x0) {
    piVar5 = (int *)FUN_6f272370(uVar4);
  }
  else {
    piVar5 = (int *)FUN_6f272380();
  }
  if ((piVar5 == (int *)0x0) || (local_24 = piVar5, iVar6 = FUN_6f037350(), iVar6 == 0)) {
LAB_6f373cc9:
    piVar5 = (int *)0x0;
    local_24 = (int *)0x0;
LAB_6f373cce:
    local_1c = 0;
  }
  else {
    iVar13 = 0;
    if (*(int *)(iVar6 + 0xc) == 0x2b61676c) {
      iVar13 = iVar6;
    }
    if ((iVar13 == 0) || (*(int *)(iVar13 + 0x20) != 0)) goto LAB_6f373cc9;
    iVar6 = FUN_6f66e460(1);
    if (((iVar6 == 0) && (iVar6 = FUN_6f66ea60(1), iVar6 == 0)) && ((piVar5[0x92] & 0x200U) == 0))
    goto LAB_6f373cce;
    local_1c = 1;
  }
  if (piVar5 == (int *)0x0) {
LAB_6f373cee:
    local_2c = 0;
  }
  else {
    iVar6 = FUN_6f651540(param_1);
    local_2c = 1;
    if (iVar6 == 0) goto LAB_6f373cee;
  }
  if ((piVar5 == (int *)0x0) || (local_30 = 1, (piVar5[8] & 0x4000U) == 0)) {
    local_30 = 0;
  }
  local_20 = 0;
  param_6 = (int *)0x0;
  local_18 = 0;
  local_28 = 0;
  iVar6 = 0;
  if (uVar8 != 0) {
    do {
      piVar5 = *(int **)(param_2[2] + local_28 * 4);
      iVar6 = (int)param_1;
      uVar7 = (**(code **)(*piVar5 + 0xec))(param_1);
      iVar6 = FUN_6f1ccf30(uVar7,iVar6);
      if (iVar6 != 0) {
        local_20 = local_20 + 1;
        iVar6 = FUN_6f66e460(1);
        if (((iVar6 == 0) && (iVar6 = FUN_6f66ea60(1), iVar6 == 0)) &&
           ((piVar5[0x92] & 0x200U) == 0)) {
          if ((piVar5[8] & 0x4000U) != 0) {
            local_18 = local_18 + 1;
          }
        }
        else {
          param_6 = (int *)((int)param_6 + 1);
        }
      }
      local_28 = local_28 + 1;
      iVar6 = (int)param_6;
    } while (local_28 < uVar8);
  }
  if ((param_4 == (int *)0x0) || (cVar12 = '\x01', local_2c == 0)) {
    cVar12 = '\x03';
  }
  local_44 = 0;
  local_40 = 0;
  local_3c = 0;
  *param_3 = cVar12;
  local_38 = 0;
  local_8 = 0;
  if (local_20 != 0) {
    if (local_20 == iVar6) {
      piVar5 = *(int **)param_2[2];
      if ((param_4 != (int *)0x0) && (local_1c != 0)) {
        piVar5 = local_24;
      }
      puVar9 = (undefined4 *)FUN_6f24a530();
      if (piVar5 == (int *)0x0) {
LAB_6f373ef8:
        param_6 = (int *)0x0;
      }
      else {
        FUN_6f667470();
        (**(code **)(*piVar5 + 0x1c))();
        iVar6 = FUN_6f02fbf0();
        param_6 = piVar5;
        if (iVar6 == 0) goto LAB_6f373ef8;
      }
      piVar11 = (int *)*puVar9;
      if (piVar11 != param_6) {
        if (piVar11 != (int *)0x0) {
          piVar2 = piVar11 + 1;
          *piVar2 = *piVar2 + -1;
          if (*piVar2 == 0) {
            (**(code **)*piVar11)();
          }
        }
        if ((param_6 != (int *)0x0) && (piVar5 != (int *)0x0)) {
          piVar5[1] = piVar5[1] + 1;
        }
        *puVar9 = param_6;
      }
      param_6 = (int *)0x0;
      if (uVar8 != 0) {
        do {
          piVar11 = *(int **)(param_2[2] + (int)param_6 * 4);
          if (((piVar11 != (int *)0x0) && (piVar11 != piVar5)) &&
             ((param_7 != 0 ||
              (((iVar6 = FUN_6f651540(param_1), iVar6 != 0 &&
                (((iVar6 = FUN_6f66e460(1), iVar6 != 0 || (iVar6 = FUN_6f66ea60(1), iVar6 != 0)) ||
                 ((piVar11[0x92] & 0x200U) != 0)))) && (piVar11[0xc] == piVar5[0xc])))))) {
            FUN_6f24a530(piVar11);
            FUN_6f1bde60(piVar11);
          }
          param_6 = (int *)((int)param_6 + 1);
        } while (param_6 < uVar8);
      }
      if ((param_4 == (int *)0x0) || (cVar12 = '\x01', local_1c == 0)) {
        *param_3 = '\x03';
        goto LAB_6f37433f;
      }
    }
    else {
      if (param_9 != 0) {
LAB_6f3740a2:
        if (param_8 == 0) {
          if ((local_1c != 0) || ((param_9 == 0 && (local_30 != 0)))) {
            *param_3 = '\x03';
          }
          uVar8 = 0;
          if (local_14 != 0) {
            do {
              piVar5 = *(int **)(uVar8 * 4 + param_2[2]);
              if ((((piVar5 != (int *)0x0) &&
                   (iVar6 = (**(code **)(*piVar5 + 0xec))(), (undefined4 *)iVar6 == param_1)) &&
                  (iVar6 = FUN_6f66e460(1), iVar6 == 0)) &&
                 ((iVar6 = FUN_6f66ea60(1), iVar6 == 0 && ((piVar5[0x92] & 0x200U) == 0)))) {
                FUN_6f24a530(piVar5);
                FUN_6f1bde60(piVar5);
                piVar5 = (int *)(param_2[2] + uVar8 * 4);
                puVar9 = (undefined4 *)*piVar5;
                if (puVar9 != (undefined4 *)0x0) {
                  piVar11 = puVar9 + 1;
                  *piVar11 = *piVar11 + -1;
                  if (*piVar11 == 0) {
                    (**(code **)*puVar9)();
                  }
                  *piVar5 = 0;
                }
              }
              uVar8 = uVar8 + 1;
            } while (uVar8 < local_14);
          }
          param_2 = (uint *)0x0;
          if (local_14 != 0) {
            do {
              piVar5 = *(int **)(puVar3[2] + (int)param_2 * 4);
              if (((piVar5 != (int *)0x0) && (iVar6 = FUN_6f651540(param_1), iVar6 != 0)) &&
                 ((iVar6 = FUN_6f66e460(1), iVar6 == 0 &&
                  ((iVar6 = FUN_6f66ea60(1), iVar6 == 0 && ((piVar5[0x92] & 0x200U) == 0)))))) {
                piVar11 = (int *)FUN_6f24a530();
                FUN_6f667470();
                (**(code **)(*piVar5 + 0x1c))();
                iVar6 = FUN_6f02fbf0();
                puVar14 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar5);
                puVar9 = (undefined4 *)*piVar11;
                if (puVar9 != puVar14) {
                  if (puVar9 != (undefined4 *)0x0) {
                    piVar2 = puVar9 + 1;
                    *piVar2 = *piVar2 + -1;
                    if (*piVar2 == 0) {
                      (**(code **)*puVar9)();
                    }
                  }
                  if (puVar14 != (undefined4 *)0x0) {
                    piVar5[1] = piVar5[1] + 1;
                  }
                  *piVar11 = (int)puVar14;
                }
              }
              param_2 = (uint *)((int)param_2 + 1);
            } while (param_2 < local_14);
          }
        }
        else {
          uVar4 = 0;
          if (uVar8 != 0) {
            do {
              piVar5 = *(int **)(uVar4 * 4 + param_2[2]);
              if ((piVar5 != (int *)0x0) &&
                 (iVar6 = (**(code **)(*piVar5 + 0xec))(), (undefined4 *)iVar6 == param_1)) {
                FUN_6f24a530(piVar5);
                FUN_6f1bde60(piVar5);
                piVar5 = (int *)(param_2[2] + uVar4 * 4);
                puVar9 = (undefined4 *)*piVar5;
                if (puVar9 != (undefined4 *)0x0) {
                  piVar11 = puVar9 + 1;
                  *piVar11 = *piVar11 + -1;
                  if (*piVar11 == 0) {
                    (**(code **)*puVar9)();
                  }
                  *piVar5 = 0;
                }
              }
              uVar4 = uVar4 + 1;
              uVar8 = local_14;
            } while (uVar4 < local_14);
          }
          param_2 = (uint *)0x0;
          if (uVar8 != 0) {
            do {
              piVar5 = *(int **)(puVar3[2] + (int)param_2 * 4);
              if ((piVar5 != (int *)0x0) && (iVar6 = FUN_6f651540(param_1), iVar6 != 0)) {
                uVar8 = local_40 + 1;
                if (local_44 < uVar8) {
                  uVar4 = local_38;
                  if (local_38 == 0) {
                    uVar4 = FUN_6f1bf980(uVar8);
                  }
                  if (uVar8 % uVar4 != 0) {
                    uVar8 = uVar8 + (uVar4 - uVar8 % uVar4);
                  }
                  FUN_6f1c8d30(uVar8);
                }
                param_4 = (int *)(local_3c + local_40 * 4);
                local_40 = local_40 + 1;
                if (param_4 == (int *)0x0) {
                  param_4 = (int *)0x0;
                }
                else {
                  *param_4 = 0;
                }
                local_8 = local_8 & 0xffffff00;
                FUN_6f667470();
                (**(code **)(*piVar5 + 0x1c))();
                iVar6 = FUN_6f02fbf0();
                puVar14 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar5);
                puVar9 = (undefined4 *)*param_4;
                if (puVar9 != puVar14) {
                  if (puVar9 != (undefined4 *)0x0) {
                    piVar11 = puVar9 + 1;
                    *piVar11 = *piVar11 + -1;
                    if (*piVar11 == 0) {
                      (**(code **)*puVar9)();
                    }
                  }
                  if (puVar14 != (undefined4 *)0x0) {
                    piVar5[1] = piVar5[1] + 1;
                  }
                  *param_4 = (int)puVar14;
                }
              }
              param_2 = (uint *)((int)param_2 + 1);
            } while (param_2 < local_14);
          }
        }
        goto LAB_6f37433f;
      }
      if (local_20 == local_18) {
        iVar6 = *(int *)param_2[2];
        iVar13 = iVar6;
        FUN_6f24a530(iVar6);
        FUN_6f1bde60(iVar13);
        uVar8 = 0;
        if (local_14 != 0) {
          do {
            iVar13 = *(int *)(param_2[2] + uVar8 * 4);
            if (((iVar13 != 0) && (iVar13 != iVar6)) &&
               ((iVar10 = FUN_6f651540(param_1), iVar10 != 0 &&
                (((*(uint *)(iVar13 + 0x20) & 0x4000) != 0 &&
                 (*(int *)(iVar13 + 0x30) == *(int *)(iVar6 + 0x30))))))) {
              FUN_6f24a530(iVar13);
              FUN_6f1bde60(iVar13);
            }
            uVar8 = uVar8 + 1;
          } while (uVar8 < local_14);
        }
      }
      else {
        if (((iVar6 == 0) || (local_18 == 0)) || (local_20 != iVar6 + local_18)) goto LAB_6f3740a2;
        uVar8 = 0;
        if (local_14 != 0) {
          do {
            iVar6 = *(int *)(param_2[2] + uVar8 * 4);
            if (((iVar6 != 0) && (iVar13 = FUN_6f651540(param_1), iVar13 != 0)) &&
               ((*(uint *)(iVar6 + 0x20) & 0x4000) != 0)) {
              FUN_6f24a530(iVar6);
              FUN_6f1bde60(iVar6);
            }
            uVar8 = uVar8 + 1;
          } while (uVar8 < local_14);
        }
      }
      cVar12 = (param_4 == (int *)0x0) * '\x02' + '\x01';
    }
    *param_3 = cVar12;
    goto LAB_6f37433f;
  }
  piVar5 = (int *)param_2[2];
  uVar8 = FUN_6f1bf980(1);
  iVar6 = 1;
  iVar13 = (int)(1 % (ulonglong)uVar8);
  if (iVar13 != 0) {
    iVar6 = (uVar8 - iVar13) + 1;
  }
  FUN_6f1c8d30(iVar6);
  uVar8 = local_40 + 1;
  param_1 = (undefined4 *)(local_3c + local_40 * 4);
  if (param_1 == (undefined4 *)0x0) {
    param_1 = (undefined4 *)0x0;
  }
  else {
    *param_1 = 0;
  }
  piVar5 = (int *)*piVar5;
  local_8 = local_8 & 0xffffff00;
  local_40 = uVar8;
  if (piVar5 == (int *)0x0) {
LAB_6f373e6b:
    piVar11 = (int *)0x0;
  }
  else {
    FUN_6f667470();
    (**(code **)(*piVar5 + 0x1c))();
    iVar6 = FUN_6f02fbf0();
    piVar11 = piVar5;
    if (iVar6 == 0) goto LAB_6f373e6b;
  }
  piVar2 = (int *)*param_1;
  if (piVar2 != piVar11) {
    if (piVar2 != (int *)0x0) {
      piVar1 = piVar2 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*piVar2)();
      }
    }
    if ((piVar11 != (int *)0x0) && (piVar5 != (int *)0x0)) {
      piVar5[1] = piVar5[1] + 1;
    }
    *param_1 = piVar11;
  }
  *param_3 = '\x03';
LAB_6f37433f:
  if (*param_3 == '\x03') {
    param_5 = 0xc;
  }
  uVar8 = local_40;
  if (param_5 < local_40) {
    uVar8 = param_5;
  }
  FUN_6f1cb860(uVar8);
  iVar6 = local_3c;
  uVar8 = local_40;
  if (puVar3 != &local_44) {
    uVar4 = 0;
    if (puVar3[1] != 0) {
      do {
        puVar9 = *(undefined4 **)(puVar3[2] + uVar4 * 4);
        if (puVar9 != (undefined4 *)0x0) {
          piVar5 = puVar9 + 1;
          *piVar5 = *piVar5 + -1;
          if (*piVar5 == 0) {
            (**(code **)*puVar9)();
          }
        }
        uVar4 = uVar4 + 1;
      } while (uVar4 < puVar3[1]);
    }
    *puVar3 = uVar8;
    if ((puVar3[2] != 0) || (uVar8 != 0)) {
      uVar4 = Ordinal_405(puVar3[2],uVar8 * 4,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
      puVar3[2] = uVar4;
    }
    uVar4 = 0;
    if (uVar8 != 0) {
      do {
        piVar5 = (int *)(puVar3[2] + uVar4 * 4);
        if (piVar5 != (int *)0x0) {
          iVar13 = *(int *)(iVar6 + uVar4 * 4);
          *piVar5 = iVar13;
          if (iVar13 != 0) {
            *(int *)(iVar13 + 4) = *(int *)(iVar13 + 4) + 1;
          }
        }
        uVar4 = uVar4 + 1;
      } while (uVar4 < uVar8);
    }
    puVar3[1] = uVar8;
  }
  uVar8 = 0;
  puVar3[3] = local_38;
  local_8 = 0xffffffff;
  if (local_40 != 0) {
    do {
      puVar9 = *(undefined4 **)(local_3c + uVar8 * 4);
      if (puVar9 != (undefined4 *)0x0) {
        piVar5 = puVar9 + 1;
        *piVar5 = *piVar5 + -1;
        if (*piVar5 == 0) {
          (**(code **)*puVar9)();
        }
      }
      uVar8 = uVar8 + 1;
    } while (uVar8 < local_40);
  }
  if (local_3c != 0) {
    Ordinal_403(local_3c,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  ExceptionList = local_10;
  return;
}

