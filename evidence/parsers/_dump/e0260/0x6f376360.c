
undefined4 FUN_6f376360(uint param_1)

{
  int *piVar1;
  int *piVar2;
  byte bVar3;
  int iVar4;
  int iVar5;
  undefined4 uVar6;
  int in_ECX;
  uint uVar7;
  int iVar8;
  float10 fVar9;
  undefined1 auStack_98 [20];
  undefined4 uStack_84;
  int iStack_80;
  uint uStack_7c;
  int *piStack_78;
  uint *puStack_74;
  undefined4 *puStack_70;
  int *piStack_6c;
  uint local_68;
  undefined4 local_58;
  uint local_54;
  int local_50;
  undefined4 local_4c;
  undefined4 local_48;
  uint local_44;
  int local_40;
  undefined4 local_3c;
  undefined4 local_38;
  uint local_34;
  int local_30;
  undefined4 local_2c;
  undefined1 *local_28;
  undefined4 local_24;
  int local_20;
  uint local_1c;
  int local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dc538;
  local_10 = ExceptionList;
  local_68 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  piStack_6c = (int *)0x6f37638f;
  local_18 = FUN_6f398520();
  if (*(int *)(local_18 + 0x1ac) == 0) {
    ExceptionList = local_10;
    return 0;
  }
  piStack_6c = (int *)0x6f3763b8;
  FUN_6f398520();
  piStack_6c = (int *)0x6f3763c8;
  local_28 = (undefined1 *)FUN_6f0576f0();
  piStack_6c = (int *)0x6f3763d5;
  local_1c = FUN_6f0576f0();
  iVar8 = param_1;
  iVar4 = *(int *)(param_1 + 0x10);
  if (0x113 < iVar4) goto switchD_6f376409_default;
  if (iVar4 < 0x112) {
    switch(iVar4) {
    case 2:
      goto switchD_6f376409_caseD_2;
    case 3:
    case 4:
    case 5:
    case 6:
    case 7:
    case 8:
    case 9:
    case 10:
    case 0xb:
    case 0xc:
    case 0xd:
    case 0xe:
    case 0xf:
    case 0x10:
    case 0x11:
    case 0x12:
    case 0x13:
    case 0x14:
    case 0x15:
    case 0x16:
    case 0x17:
    case 0x18:
    case 0x19:
    case 0x1a:
    case 0x1b:
    case 0x1c:
    case 0x1d:
    case 0x1e:
    case 0x1f:
    case 0x20:
    case 0x21:
    case 0x22:
    case 0x23:
    case 0x24:
    case 0x25:
    case 0x26:
    case 0x27:
    case 0x28:
    case 0x29:
    case 0x2a:
    case 0x2b:
    case 0x2c:
    case 0x2d:
    case 0x2e:
    case 0x2f:
      goto switchD_6f376409_caseD_3;
    case 0x30:
      local_14 = 9;
      break;
    case 0x31:
      local_14 = 0;
      break;
    case 0x32:
      local_14 = 1;
      break;
    case 0x33:
      local_14 = 2;
      break;
    case 0x34:
      local_14 = 3;
      break;
    case 0x35:
      local_14 = 4;
      break;
    case 0x36:
      local_14 = 5;
      break;
    case 0x37:
      local_14 = 6;
      break;
    case 0x38:
      local_14 = 7;
      break;
    case 0x39:
      local_14 = 8;
      break;
    default:
      goto switchD_6f376409_default;
    }
    piStack_6c = (int *)0x6f37646d;
    iVar4 = FUN_6f30e9a0();
    if (iVar4 == 0) {
      local_20 = DAT_6fbe4238;
      piStack_6c = (int *)(uint)*(ushort *)(DAT_6fbe4238 + 0x28);
      puStack_70 = (undefined4 *)0x6f376488;
      iVar4 = FUN_6f1c3330();
      local_24 = *(undefined4 *)(iVar4 + 0x34);
      param_1 = (uint)*(byte *)(iVar4 + 0x30);
      if (local_1c == 0) {
        piStack_6c = (int *)0x6f3765c7;
        iVar8 = FUN_6f0576f0();
        iVar4 = local_14;
        if (iVar8 == 0) {
          piStack_6c = (int *)local_14;
          puStack_70 = (undefined4 *)0x6f3768aa;
          iVar8 = FUN_6f379b40();
          if (iVar8 == 0) {
            ExceptionList = local_10;
            return 1;
          }
          piStack_6c = (int *)0x6f3768b7;
          fVar9 = (float10)FUN_6f154da0();
          local_28 = (undefined1 *)(float)fVar9;
          uVar6 = *(undefined4 *)(local_18 + 0x214);
          puStack_70 = (undefined4 *)0x6f3768cb;
          piStack_6c = (int *)uVar6;
          iVar8 = FUN_6f350bb0();
          if (iVar8 == 0) {
            piStack_6c = (int *)0x1;
            puStack_74 = (uint *)0x6f3768da;
            puStack_70 = (undefined4 *)uVar6;
            FUN_6f356ac0();
          }
          piStack_6c = (int *)0x6f3768e8;
          FUN_6f38f300();
          if ((iVar4 == *(int *)(in_ECX + 0xc)) &&
             ((float)local_28 < *(float *)(in_ECX + 0x10) + 0.5)) {
            piStack_6c = (int *)0x6f37690c;
            iVar4 = FUN_6f272380();
            if (iVar4 != 0) {
              piStack_6c = (int *)0x6f376919;
              iVar8 = FUN_6f037810();
              if (iVar8 != 0) {
                puStack_70 = (undefined4 *)0x6f376926;
                piStack_6c = (int *)iVar4;
                FUN_6f34dae0();
              }
            }
            *(undefined4 *)(in_ECX + 0xc) = 0xffffffff;
            ExceptionList = local_10;
            return 1;
          }
          *(int *)(in_ECX + 0xc) = iVar4;
          *(undefined1 **)(in_ECX + 0x10) = local_28;
          ExceptionList = local_10;
          return 1;
        }
        local_48 = 0;
        local_44 = 0;
        local_40 = 0;
        local_3c = 0;
        local_58 = 0;
        local_54 = 0;
        local_50 = 0;
        local_4c = 0;
        local_38 = 0;
        local_34 = 0;
        local_30 = 0;
        local_2c = 0;
        piStack_6c = &local_48;
        local_8 = 4;
        puStack_70 = (undefined4 *)0x6f376639;
        FUN_6f275ed0();
        piStack_6c = &local_58;
        puStack_70 = (undefined4 *)local_14;
        puStack_74 = (uint *)0x6f376648;
        FUN_6f272320();
        if (local_44 == 0) {
          piStack_6c = (int *)0x0;
          puStack_70 = (undefined4 *)0x0;
          puStack_74 = (uint *)0x6f376659;
          iVar4 = FUN_6f2724c0();
          uVar7 = (uint)(iVar4 != 0);
        }
        else {
          param_1 = 0;
          local_28 = (undefined1 *)local_54;
          local_1c = 0;
          if (local_54 != 0) {
            do {
              piVar1 = *(int **)(local_50 + local_1c * 4);
              if (piVar1 != (int *)0x0) {
                piStack_6c = (int *)0x6f3766c1;
                iVar4 = FUN_6f037810();
                if (iVar4 != 0) {
                  piStack_6c = (int *)0x6f3766cf;
                  iVar4 = (**(code **)(*piVar1 + 0x13c))();
                  if (iVar4 == 0) {
                    piStack_6c = (int *)(uint)*(ushort *)(local_20 + 0x28);
                    puStack_70 = (undefined4 *)0x6f3766e5;
                    puStack_70 = (undefined4 *)(**(code **)(*piVar1 + 0xec))();
                    puStack_74 = (uint *)0x6f3766ed;
                    iVar4 = FUN_6f1ccf30();
                    if (iVar4 == 0) {
                      param_1 = 1;
                    }
                    else {
                      uVar7 = 0;
                      if (local_34 != 0) {
                        do {
                          piVar2 = *(int **)(local_30 + uVar7 * 4);
                          if (piVar2 == (int *)0x0) {
LAB_6f376723:
                            if (uVar7 < local_34) goto LAB_6f37673b;
                            break;
                          }
                          piStack_6c = (int *)0x6f376713;
                          iVar4 = FUN_6f037810();
                          if ((iVar4 == 0) || (piVar2 == piVar1)) goto LAB_6f376723;
                          uVar7 = uVar7 + 1;
                        } while (uVar7 < local_34);
                      }
                      puStack_70 = (undefined4 *)0x6f376731;
                      piStack_6c = piVar1;
                      FUN_6f24a530();
                      puStack_70 = (undefined4 *)0x6f376738;
                      FUN_6f1bde60();
                    }
                  }
                }
              }
LAB_6f37673b:
              local_1c = local_1c + 1;
            } while (local_1c < local_28);
          }
          local_1c = 0;
          if (local_44 != 0) {
            do {
              piVar1 = *(int **)(local_40 + local_1c * 4);
              if (piVar1 != (int *)0x0) {
                piStack_6c = (int *)0x6f376779;
                iVar4 = FUN_6f037350();
                if (iVar4 != 0) {
                  iVar8 = 0;
                  if (*(int *)(iVar4 + 0xc) == 0x2b61676c) {
                    iVar8 = iVar4;
                  }
                  if ((((iVar8 != 0) && (*(int *)(iVar8 + 0x20) == 0)) &&
                      ((*(byte *)(piVar1 + 8) & 2) != 0)) && ((piVar1[0xa0] & 0x400U) == 0)) {
                    piStack_6c = (int *)0x6f3767ca;
                    iVar4 = (**(code **)(*piVar1 + 0x13c))();
                    if (iVar4 == 0) {
                      piStack_6c = (int *)0x6f3767d9;
                      iVar4 = FUN_6f635190();
                      if (iVar4 == 0) {
                        piStack_6c = (int *)0x4;
                        puStack_70 = (undefined4 *)0x0;
                        puStack_74 = (uint *)0x6f3767eb;
                        iVar4 = (**(code **)(*piVar1 + 0x100))();
                        if (iVar4 != 0) {
                          piStack_6c = (int *)(uint)*(ushort *)(local_20 + 0x28);
                          puStack_70 = (undefined4 *)0x6f376801;
                          puStack_70 = (undefined4 *)(**(code **)(*piVar1 + 0xec))();
                          puStack_74 = (uint *)0x6f376809;
                          iVar4 = FUN_6f1ccf30();
                          if (iVar4 == 0) {
                            param_1 = 1;
                          }
                          else {
                            uVar7 = 0;
                            if (local_34 != 0) {
                              do {
                                piVar2 = *(int **)(local_30 + uVar7 * 4);
                                if (piVar2 == (int *)0x0) {
LAB_6f376841:
                                  if (uVar7 < local_34) goto LAB_6f376859;
                                  break;
                                }
                                piStack_6c = (int *)0x6f376831;
                                iVar4 = FUN_6f037810();
                                if ((iVar4 == 0) || (piVar2 == piVar1)) goto LAB_6f376841;
                                uVar7 = uVar7 + 1;
                              } while (uVar7 < local_34);
                            }
                            puStack_70 = (undefined4 *)0x6f37684f;
                            piStack_6c = piVar1;
                            FUN_6f24a530();
                            puStack_70 = (undefined4 *)0x6f376856;
                            FUN_6f1bde60();
                          }
                        }
                      }
                    }
                  }
                }
              }
LAB_6f376859:
              local_1c = local_1c + 1;
            } while (local_1c < local_44);
          }
          if (local_34 != 0) {
            piStack_6c = &local_38;
            puStack_70 = (undefined4 *)local_14;
            puStack_74 = (uint *)0x6f376890;
            FUN_6f2753f0();
            piStack_6c = (int *)0x6f37689a;
            FUN_6f69f5f0();
            goto LAB_6f37666b;
          }
          piStack_6c = (int *)0x0;
          uVar7 = -(uint)(param_1 != 0);
          puStack_70 = (undefined4 *)0x0;
        }
        puStack_74 = (uint *)(uVar7 + 5);
        piStack_78 = (int *)0x6f37666b;
        FUN_6f34fc10();
LAB_6f37666b:
        local_8._0_1_ = 3;
        piStack_6c = (int *)0x6f376677;
        FUN_6f1bbf60();
        local_8 = CONCAT31(local_8._1_3_,2);
        piStack_6c = (int *)0x6f376683;
        FUN_6f1bbf60();
        local_8 = 0xffffffff;
        piStack_6c = (int *)0x6f376692;
        FUN_6f1bbf60();
        ExceptionList = local_10;
        return 1;
      }
      local_38 = 0;
      local_34 = 0;
      local_30 = 0;
      local_2c = 0;
      local_48 = 0;
      local_44 = 0;
      local_40 = 0;
      local_3c = 0;
      piStack_6c = &local_38;
      local_8 = 1;
      puStack_70 = (undefined4 *)0x6f3764ed;
      FUN_6f275ed0();
      if (local_34 == 0) {
        piStack_6c = (int *)0x0;
        puStack_70 = (undefined4 *)0x0;
        puStack_74 = (uint *)0x6f3764fe;
        iVar4 = FUN_6f2724c0();
        uVar7 = (uint)(iVar4 != 0);
      }
      else {
        bVar3 = 0;
        uVar7 = 0;
        if (local_34 != 0) {
          do {
            piVar1 = *(int **)(local_30 + uVar7 * 4);
            if (piVar1 != (int *)0x0) {
              piStack_6c = (int *)0x6f376551;
              iVar4 = FUN_6f037810();
              if (iVar4 != 0) {
                piStack_6c = (int *)param_1;
                puStack_70 = (undefined4 *)0x6f376562;
                puStack_70 = (undefined4 *)(**(code **)(*piVar1 + 0xec))();
                puStack_74 = (uint *)0x6f37656b;
                iVar4 = FUN_6f1ccf30();
                if (iVar4 == 0) {
                  bVar3 = 1;
                }
                else {
                  puStack_70 = (undefined4 *)0x6f37657d;
                  piStack_6c = piVar1;
                  FUN_6f24a530();
                  puStack_70 = (undefined4 *)0x6f376584;
                  FUN_6f1bde60();
                }
              }
            }
            uVar7 = uVar7 + 1;
          } while (uVar7 < local_34);
        }
        if (local_44 != 0) {
          piStack_6c = &local_48;
          puStack_70 = (undefined4 *)local_14;
          puStack_74 = (uint *)0x6f3765b1;
          FUN_6f2753f0();
          piStack_6c = (int *)0x6f3765bb;
          FUN_6f69f5f0();
          goto LAB_6f376510;
        }
        piStack_6c = (int *)0x0;
        uVar7 = -(uint)bVar3;
        puStack_70 = (undefined4 *)0x0;
      }
      puStack_74 = (uint *)(uVar7 + 5);
      piStack_78 = (int *)0x6f376510;
      FUN_6f34fc10();
LAB_6f376510:
      local_8 = local_8 & 0xffffff00;
      piStack_6c = (int *)0x6f37651c;
      FUN_6f1bbf60();
      local_8 = 0xffffffff;
      piStack_6c = (int *)0x6f37652b;
      FUN_6f1bbf60();
      ExceptionList = local_10;
      return 1;
    }
  }
  else {
switchD_6f376409_caseD_2:
    piStack_6c = (int *)0x6f376949;
    iVar4 = FUN_6f0576f0();
    if (iVar4 == 0) {
      piStack_6c = (int *)0x6f376959;
      iVar8 = FUN_6f0576f0();
      if (iVar8 != 0) goto LAB_6f376961;
LAB_6f37696a:
      piStack_6c = (int *)0x6f376974;
      iVar8 = FUN_6f0576f0();
      piStack_6c = (int *)0x0;
      if (iVar8 != 0) goto LAB_6f376978;
    }
    else {
LAB_6f376961:
      if (iVar4 == 0) goto LAB_6f37696a;
LAB_6f376978:
      piStack_6c = (int *)0x1;
    }
    if (*(int *)(local_18 + 0x1d8) != 0) {
      piStack_6c = (int *)(uint)(iVar4 == 0);
    }
    puStack_70 = (undefined4 *)0x6f3769b2;
    FUN_6f37a570();
    iVar8 = param_1;
  }
switchD_6f376409_caseD_3:
switchD_6f376409_default:
  if ((local_28 == (undefined1 *)0x0) && (local_1c == 0)) {
    iVar4 = *(int *)(iVar8 + 0x10);
    if ((iVar4 < 0x300) || (0x304 < iVar4)) {
      piStack_6c = (int *)0x6f3769f3;
      iVar4 = FUN_6f30e9a0();
      if (iVar4 == 0) {
        if ((*(int *)(iVar8 + 0x10) != 0x307) && (*(int *)(iVar8 + 0x10) != 0x100)) {
          piStack_6c = (int *)&param_1;
          puStack_70 = &local_24;
          puStack_74 = &local_1c;
          piStack_78 = &local_18;
          local_28 = auStack_98;
          FUN_6f371760(iVar8);
          local_8 = 5;
          FUN_6f398520();
          local_8 = 0xffffffff;
          iVar5 = FUN_6f39c5b0();
          iVar4 = param_1;
          if (iVar5 == 0) {
            piStack_6c = (int *)&param_1;
            puStack_70 = &local_24;
            puStack_74 = &local_1c;
            piStack_78 = &local_18;
            local_28 = auStack_98;
            FUN_6f371760(iVar8);
            local_8 = 6;
            FUN_6f398520();
            local_8 = 0xffffffff;
            iVar4 = FUN_6f39c720();
            if (iVar4 == 0) {
              ExceptionList = local_10;
              return 1;
            }
            piStack_6c = (int *)0x6f376bc6;
            FUN_6f33b410();
            piStack_6c = (int *)0x1;
            puStack_70 = (undefined4 *)0x0;
          }
          else {
            iVar8 = 0;
            if (local_1c == 0xd0020) {
              piStack_6c = (int *)0x6f376a6c;
              FUN_6f2529a0();
            }
            else if ((((local_1c == 0xd001a) || (local_1c == 0xd001b)) || (local_1c == 0xd001c)) ||
                    (((local_1c == 0xd001d || (local_1c == 0xd001e)) || (local_1c == 0xd01f3)))) {
              piStack_6c = (int *)0x6f376b4a;
              FUN_6f252a10();
            }
            else if ((((local_1c == 0xd003b) || (local_1c == 0xd003c)) ||
                     ((((local_1c == 0xd003d ||
                        ((((local_1c == 0xd003e || (local_1c == 0xd003f)) || (local_1c == 0xd0040))
                         || ((local_1c == 0xd0041 || (local_1c == 0xd0042)))))) ||
                       (local_1c == 0xd0043)) || ((local_1c == 0xd0044 || (local_1c == 0xd0045))))))
                    || (((local_1c == 0xd0046 ||
                         (((local_1c == 0xd01ee || (local_1c == 0xd01ef)) || (local_1c == 0xd01f0)))
                         ) || (local_1c == 0xd01f1)))) {
              param_1 = 0;
              iVar8 = iVar4;
            }
            piStack_6c = (int *)0x6f376b4f;
            FUN_6f33b410();
            piStack_6c = (int *)0x0;
            puStack_70 = (undefined4 *)iVar8;
          }
          puStack_74 = (uint *)param_1;
          piStack_78 = (int *)local_24;
          uStack_7c = local_1c;
          iStack_80 = local_18;
          uStack_84 = 0x6f376b65;
          uVar6 = FUN_6f3752c0();
          ExceptionList = local_10;
          return uVar6;
        }
        piStack_6c = (int *)0x1;
        puStack_70 = (undefined4 *)0x6f376bd6;
        FUN_6f34e180();
      }
    }
    else {
      piStack_6c = (int *)(iVar4 + -0x300);
      puStack_70 = (undefined4 *)0x6f3769e9;
      FUN_6f34e100();
    }
  }
  ExceptionList = local_10;
  return 1;
}

